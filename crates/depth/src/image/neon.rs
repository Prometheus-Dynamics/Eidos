#![allow(unsafe_code)]
//! NEON forms of the half downsample and the bilinear remap (written,
//! untested on board): the scalar rows' operations in their order, so the
//! results match bit for bit.

use core::arch::aarch64::*;
use eidos_frame::BorrowedLuma;

/// NEON is part of the AArch64 baseline.
#[inline(always)]
pub(super) fn available() -> bool {
    true
}

/// `out[i]` is the rounded mean of the 2x2 block at `2 i` of rows `a`, `b`.
#[inline]
pub(super) fn half_row(a: &[u8], b: &[u8], out: &mut [u8]) {
    assert!(a.len() >= out.len() * 2 && b.len() >= out.len() * 2);
    // SAFETY: NEON is baseline on aarch64; asserted above.
    unsafe { half_row_neon(a, b, out) }
}

#[target_feature(enable = "neon")]
fn half_row_neon(a: &[u8], b: &[u8], out: &mut [u8]) {
    let n = out.len();
    let mut i = 0;
    while i + 8 <= n {
        // SAFETY: `i + 8 <= n`; each row holds `2 n` bytes, `out` `n`.
        unsafe {
            let top = vpaddlq_u8(vld1q_u8(a.as_ptr().add(2 * i)));
            let bottom = vpaddlq_u8(vld1q_u8(b.as_ptr().add(2 * i)));
            let mean = vshrn_n_u16::<2>(vaddq_u16(vaddq_u16(top, bottom), vdupq_n_u16(2)));
            vst1_u8(out.as_mut_ptr().add(i), mean);
        }
        i += 8;
    }
    for k in i..n {
        let sum = u16::from(a[2 * k])
            + u16::from(a[2 * k + 1])
            + u16::from(b[2 * k])
            + u16::from(b[2 * k + 1]);
        out[k] = ((sum + 2) >> 2) as u8;
    }
}

/// [`super::remap_bilinear`] into `dst` (`points.len()` bytes).
#[inline]
pub(super) fn remap_bilinear(
    src: BorrowedLuma<'_>,
    points: &[[f32; 2]],
    border: u8,
    dst: &mut [u8],
) {
    assert!(dst.len() >= points.len());
    // SAFETY: NEON is baseline on aarch64; every read is checked below.
    unsafe { remap_bilinear_neon(src, points, border, dst) }
}

#[target_feature(enable = "neon")]
fn remap_bilinear_neon(src: BorrowedLuma<'_>, points: &[[f32; 2]], border: u8, dst: &mut [u8]) {
    let (width, height) = (src.width(), src.height());
    if points.is_empty() {
        return;
    }
    assert!(width > 0 && height > 0);
    let max_x = vdupq_n_f32((width - 1) as f32);
    let max_y = vdupq_n_f32((height - 1) as f32);
    let zero = vdupq_n_f32(0.0);
    let mut i = 0;
    let (mut xs, mut ys) = ([0u32; 4], [0u32; 4]);
    let mut taps = [[0.0f32; 4]; 4];
    while i + 4 <= points.len() {
        // SAFETY: `i + 4 <= points.len()`; `[f32; 2]` is two packed `f32`.
        let p = unsafe { vld2q_f32(points.as_ptr().add(i).cast::<f32>()) };
        let (x, y) = (p.0, p.1);
        // False on NaN, as the scalar test.
        let inside = vandq_u32(
            vandq_u32(vcgeq_f32(x, zero), vcgeq_f32(y, zero)),
            vandq_u32(vcleq_f32(x, max_x), vcleq_f32(y, max_y)),
        );
        // Lanes outside read pixel (0, 0); `inside` then drops them.
        let x0 = vandq_u32(vcvtq_u32_f32(x), inside);
        let y0 = vandq_u32(vcvtq_u32_f32(y), inside);
        // SAFETY: each array holds four `u32`.
        unsafe {
            vst1q_u32(xs.as_mut_ptr(), x0);
            vst1q_u32(ys.as_mut_ptr(), y0);
        }
        for lane in 0..4 {
            let (lx, ly) = (xs[lane] as usize, ys[lane] as usize);
            let right = (lx + 1).min(width - 1);
            let below = (ly + 1).min(height - 1);
            let (r0, r1) = (src.line(ly), src.line(below));
            taps[0][lane] = f32::from(r0[lx]);
            taps[1][lane] = f32::from(r0[right]);
            taps[2][lane] = f32::from(r1[lx]);
            taps[3][lane] = f32::from(r1[right]);
        }
        // SAFETY: each array holds four `f32`.
        let [p00, p01, p10, p11] = unsafe { taps.map(|tap| vld1q_f32(tap.as_ptr())) };
        let fx = vsubq_f32(x, vcvtq_f32_u32(x0));
        let fy = vsubq_f32(y, vcvtq_f32_u32(y0));
        let top = vaddq_f32(p00, vmulq_f32(vsubq_f32(p01, p00), fx));
        let bottom = vaddq_f32(p10, vmulq_f32(vsubq_f32(p11, p10), fx));
        let value = vaddq_f32(
            vaddq_f32(top, vmulq_f32(vsubq_f32(bottom, top), fy)),
            vdupq_n_f32(0.5),
        );
        let out = vbslq_u32(inside, vcvtq_u32_f32(value), vdupq_n_u32(u32::from(border)));
        let mut lanes = [0u32; 4];
        // SAFETY: `lanes` holds four `u32`.
        unsafe { vst1q_u32(lanes.as_mut_ptr(), out) };
        for (dst, lane) in dst[i..i + 4].iter_mut().zip(lanes) {
            *dst = lane as u8;
        }
        i += 4;
    }
    let (mx, my) = ((width - 1) as f32, (height - 1) as f32);
    for (dst, &[x, y]) in dst[i..points.len()].iter_mut().zip(&points[i..]) {
        *dst = if x >= 0.0 && y >= 0.0 && x <= mx && y <= my {
            crate::image::sample_bilinear(src.as_borrowed(), x, y)
        } else {
            border
        };
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;
    use alloc::vec::Vec;

    use super::*;

    fn noise(seed: &mut u64) -> u64 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed
    }

    #[test]
    fn neon_downsample_and_remap_match_scalar_exactly() {
        crate::accel::conform(
            "eidos.depth.depth_downsample_remap",
            daedalus_accel::Backend::Neon64,
            || {
                let mut seed = 0x2545_f491_4f6c_dd1du64;
                let sizes = (2usize..=72).map(|w| (w, 2 + w % 5, w % 3)).chain([
                    (95, 4, 1),
                    (127, 5, 0),
                    (129, 6, 2),
                    (257, 3, 3),
                    (321, 6, 2),
                ]);
                for (width, height, pad) in sizes {
                    let stride = width + pad;
                    let data: Vec<u8> = (0..stride * height)
                        .map(|_| noise(&mut seed) as u8)
                        .collect();
                    let image = BorrowedLuma::grey(&data, width, height, stride).unwrap();
                    let half = width / 2;
                    for y in 0..height / 2 {
                        let (a, b) = (image.line(2 * y), image.line(2 * y + 1));
                        let mut lanes = vec![0u8; half];
                        half_row(a, b, &mut lanes);
                        let scalar: Vec<u8> = (0..half)
                            .map(|i| {
                                let sum = u16::from(a[2 * i])
                                    + u16::from(a[2 * i + 1])
                                    + u16::from(b[2 * i])
                                    + u16::from(b[2 * i + 1]);
                                ((sum + 2) >> 2) as u8
                            })
                            .collect();
                        assert_eq!(lanes, scalar, "half row {y} of {width}x{height}");
                    }
                    let (mx, my) = ((width - 1) as f32, (height - 1) as f32);
                    let mut points = Vec::new();
                    for _ in 0..67 {
                        let u = (noise(&mut seed) % 10_000) as f32 / 10_000.0;
                        let v = (noise(&mut seed) % 10_000) as f32 / 10_000.0;
                        points.push([u * (mx + 2.0) - 1.0, v * (my + 2.0) - 1.0]);
                    }
                    points.extend([
                        [0.0, 0.0],
                        [mx, my],
                        [mx, 0.0],
                        [0.0, my],
                        [-0.0, 0.5],
                        [mx + 1e-3, 0.0],
                        [f32::NAN, 0.0],
                        [0.5, f32::INFINITY],
                        [-1e-7, 0.0],
                    ]);
                    for border in [0u8, 77] {
                        let mut lanes = vec![0u8; points.len()];
                        remap_bilinear(image.as_borrowed(), &points, border, &mut lanes);
                        let scalar: Vec<u8> = points
                            .iter()
                            .map(|&[x, y]| {
                                if x >= 0.0 && y >= 0.0 && x <= mx && y <= my {
                                    crate::image::sample_bilinear(image.as_borrowed(), x, y)
                                } else {
                                    border
                                }
                            })
                            .collect();
                        assert_eq!(lanes, scalar, "remap {width}x{height}");
                    }
                }
            },
        );
    }
}
