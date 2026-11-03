//! The interior run of a view's warp: bilinear samples at positions
//! `(ax + sx t, ay + sy t)` in 1/256 pixel for `t = t0, t0 + 1, ...`, all at
//! least a pixel inside the image's last column and row (`sample_interior`).
//! With `neon` on aarch64 eight samples a step: the positions in f32 lanes
//! (a multiply, then an add, as the scalar), each pixel's two byte pairs
//! loaded as u16, and the blend in u16 and u32 lanes. Same bytes as the
//! scalar. Written, untested on board.

/// Writes the samples for `t = t0..t0 + dst.len()` into `dst`.
#[inline]
pub(super) fn interior_row(
    data: &[u8],
    stride: usize,
    (ax, ay): (f32, f32),
    (sx, sy): (f32, f32),
    t0: f32,
    dst: &mut [u8],
) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return neon::interior_row(data, stride, (ax, ay), (sx, sy), t0, dst);
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    scalar(data, stride, (ax, ay), (sx, sy), t0, dst)
}

#[cfg_attr(
    all(feature = "neon", target_arch = "aarch64", not(test)),
    allow(dead_code)
)]
#[inline(always)]
fn scalar(
    data: &[u8],
    stride: usize,
    (ax, ay): (f32, f32),
    (sx, sy): (f32, f32),
    t0: f32,
    dst: &mut [u8],
) {
    let mut t = t0;
    for d in dst {
        *d = super::sample_interior(data, stride, ax + sx * t, ay + sy * t);
        t += 1.0;
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code)]
mod neon {
    use core::arch::aarch64::*;

    pub(super) fn interior_row(
        data: &[u8],
        stride: usize,
        (ax, ay): (f32, f32),
        (sx, sy): (f32, f32),
        t0: f32,
        dst: &mut [u8],
    ) {
        let groups = dst.len() / 8;
        // The lanes index `data` in u32: fall back where it may not fit.
        if groups == 0 || data.len() > u32::MAX as usize || stride > u16::MAX as usize {
            return super::scalar(data, stride, (ax, ay), (sx, sy), t0, dst);
        }
        // SAFETY: NEON is part of the AArch64 base ISA; every load is
        // bounds-checked against `data` (one check per eight samples).
        unsafe { groups_of_eight(data, stride, (ax, ay), (sx, sy), t0, &mut dst[..groups * 8]) };
        let done = groups * 8;
        super::scalar(
            data,
            stride,
            (ax, ay),
            (sx, sy),
            t0 + done as f32,
            &mut dst[done..],
        );
    }

    #[inline(always)]
    unsafe fn groups_of_eight(
        data: &[u8],
        stride: usize,
        (ax, ay): (f32, f32),
        (sx, sy): (f32, f32),
        t0: f32,
        dst: &mut [u8],
    ) {
        unsafe {
            const STEPS: [f32; 4] = [0.0, 1.0, 2.0, 3.0];
            let mut t = vaddq_f32(vdupq_n_f32(t0), vld1q_f32(STEPS.as_ptr()));
            let four = vdupq_n_f32(4.0);
            let (axv, ayv, sxv, syv) = (
                vdupq_n_f32(ax),
                vdupq_n_f32(ay),
                vdupq_n_f32(sx),
                vdupq_n_f32(sy),
            );
            let stride_v = vdupq_n_u32(stride as u32);
            let low = vdupq_n_u32(255);
            // The last index whose quad (`at..at + stride + 2`) is inside.
            let last = (data.len() - stride - 2) as u32;
            let base = data.as_ptr();
            for out in dst.chunks_exact_mut(8) {
                let mut at = [vdupq_n_u32(0); 2];
                let mut fx = [vdupq_n_u32(0); 2];
                let mut fy = [vdupq_n_u32(0); 2];
                for half in 0..2 {
                    // `x256 as i32 as u32`: truncation toward zero.
                    let xi =
                        vreinterpretq_u32_s32(vcvtq_s32_f32(vaddq_f32(axv, vmulq_f32(sxv, t))));
                    let yi =
                        vreinterpretq_u32_s32(vcvtq_s32_f32(vaddq_f32(ayv, vmulq_f32(syv, t))));
                    at[half] = vmlaq_u32(vshrq_n_u32::<8>(xi), vshrq_n_u32::<8>(yi), stride_v);
                    fx[half] = vandq_u32(xi, low);
                    fy[half] = vandq_u32(yi, low);
                    t = vaddq_f32(t, four);
                }
                assert!(vmaxvq_u32(vmaxq_u32(at[0], at[1])) <= last);
                let mut index = [0u32; 8];
                vst1q_u32(index.as_mut_ptr(), at[0]);
                vst1q_u32(index.as_mut_ptr().add(4), at[1]);
                // Each pixel's top and bottom pairs, as u16 (low byte first).
                let mut top = vdupq_n_u16(0);
                let mut bottom = vdupq_n_u16(0);
                macro_rules! lane {
                    ($k:literal) => {
                        let p = base.add(index[$k] as usize);
                        top = vsetq_lane_u16::<$k>(p.cast::<u16>().read_unaligned(), top);
                        bottom = vsetq_lane_u16::<$k>(
                            p.add(stride).cast::<u16>().read_unaligned(),
                            bottom,
                        );
                    };
                }
                lane!(0);
                lane!(1);
                lane!(2);
                lane!(3);
                lane!(4);
                lane!(5);
                lane!(6);
                lane!(7);
                let fx = vcombine_u16(vmovn_u32(fx[0]), vmovn_u32(fx[1]));
                let fy = vcombine_u16(vmovn_u32(fy[0]), vmovn_u32(fy[1]));
                // `(p0 << 8) + f (p1 - p0)` is in 0..=65280: exact in
                // wrapping u16 arithmetic.
                let blend = |pair: uint16x8_t| {
                    let (p0, p1) = (vandq_u16(pair, vdupq_n_u16(255)), vshrq_n_u16::<8>(pair));
                    vmlaq_u16(vshlq_n_u16::<8>(p0), fx, vsubq_u16(p1, p0))
                };
                let (top, bottom) = (blend(top), blend(bottom));
                // `((top << 8) + fy (bottom - top) + 2^15) >> 16`, written as
                // `top (256 - fy) + bottom fy` (the same integer) in u32.
                let wy = vsubq_u16(vdupq_n_u16(256), fy);
                let low_sum = vmlal_u16(
                    vmull_u16(vget_low_u16(top), vget_low_u16(wy)),
                    vget_low_u16(bottom),
                    vget_low_u16(fy),
                );
                let high_sum = vmlal_high_u16(vmull_high_u16(top, wy), bottom, fy);
                let samples =
                    vcombine_u16(vrshrn_n_u32::<16>(low_sum), vrshrn_n_u32::<16>(high_sum));
                vst1_u8(out.as_mut_ptr(), vmovn_u16(samples));
            }
        }
    }

    #[cfg(test)]
    mod tests {
        /// Rows of every length to 40 at random positions, steps (both
        /// signs, sub-pixel and several pixels a step) and image strides,
        /// against the scalar samples.
        #[test]
        fn neon_interior_rows_match_scalar_exactly() {
            crate::accel::conform(
                "eidos.depth.plane_sweep",
                daedalus_accel::Backend::Neon64,
                || {
                    let mut state = 0x9e37_79b9_7f4a_7c15u64;
                    let mut next = |bound: u64| {
                        state ^= state << 13;
                        state ^= state >> 7;
                        state ^= state << 17;
                        state % bound
                    };
                    for case in 0..4000 {
                        let (width, height) = (64 + next(200) as usize, 40 + next(100) as usize);
                        let stride = width + next(9) as usize;
                        let data: std::vec::Vec<u8> =
                            (0..stride * height).map(|_| next(256) as u8).collect();
                        let len = (case % 40) as usize;
                        let span = len.max(1) as f32;
                        // Both ends at least a pixel inside the last column and row.
                        let mut inside =
                            |bound: usize| 0.5 + (next(1000) as f32 / 1000.0) * (bound - 3) as f32;
                        let (x0, y0, x1, y1) =
                            (inside(width), inside(height), inside(width), inside(height));
                        let (sx, sy) = ((x1 - x0) * 256.0 / span, (y1 - y0) * 256.0 / span);
                        // A run starting `t0` steps into its grid cell.
                        let t0 = next(5) as f32;
                        let (ax, ay) = (x0 * 256.0 - sx * t0, y0 * 256.0 - sy * t0);
                        let (mut want, mut got) = (std::vec![0u8; len], std::vec![0u8; len]);
                        super::super::scalar(&data, stride, (ax, ay), (sx, sy), t0, &mut want);
                        super::interior_row(&data, stride, (ax, ay), (sx, sy), t0, &mut got);
                        assert_eq!(got, want, "case {case}");
                    }
                },
            );
        }
    }
}
