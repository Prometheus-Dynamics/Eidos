#![allow(unsafe_code)]
//! The corner-response row kernels on NEON: 4-lane `f32` derivatives,
//! 2-lane `f64` column sums, in the scalar order (no fused multiply-add).

use core::arch::aarch64::{
    float32x4_t, int16x8_t, uint16x4_t, uint16x8_t, vabsq_s16, vaddq_f32, vaddq_f64, vaddq_s16,
    vaddq_s32, vaddq_u16, vandq_u16, vandq_u32, vcgeq_f32, vcgeq_u16, vcgtq_f32, vcombine_f32,
    vcvt_f32_f64, vcvt_f64_f32, vcvt_high_f64_f32, vcvtq_f32_s32, vcvtq_f32_u32, vdupq_n_f32,
    vdupq_n_s32, vdupq_n_u16, vextq_f32, vextq_f64, vextq_s16, vextq_u16, vget_high_s16,
    vget_high_u16, vget_low_f32, vget_low_s16, vget_low_u16, vgetq_lane_f32, vld1_f32, vld1_u8,
    vld1q_f32, vld1q_f64, vld1q_s16, vld1q_u16, vmax_u16, vmaxv_u16, vmaxvq_u16, vmaxvq_u32,
    vminq_u16, vmlal_s16, vmovl_s16, vmovl_u8, vmovl_u16, vmulq_f32, vmulq_u16, vorrq_u16,
    vqaddq_u16, vreinterpretq_s16_u16, vreinterpretq_s32_u32, vreinterpretq_u16_s16, vshlq_n_s16,
    vshrq_n_u16, vsqrtq_f32, vst1q_f32, vst1q_f64, vst1q_s16, vst1q_u16, vst1q_u32, vsubq_f32,
    vsubq_f64, vsubq_s16, vsubq_s32,
};

use super::CornerMeasure;

/// The two halves of 8 `i16` lanes as `f32` vectors.
#[target_feature(enable = "neon")]
fn to_f32(v: int16x8_t) -> [float32x4_t; 2] {
    [
        vcvtq_f32_s32(vmovl_s16(vget_low_s16(v))),
        vcvtq_f32_s32(vmovl_s16(vget_high_s16(v))),
    ]
}

pub(crate) fn cov_row(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { cov_row_neon(rows, scale, outputs) }
}

/// Exact `i16` Sobel derivatives `(dx, dy)` and fused saturating `u16`
/// horizontal 3-sums `(hx, hy)` of `min(|d|, 255)^2` (`!shift`) or
/// `((|d| + 3) >> 2)^2` (`shift`).
///
/// Writes `dx_out[1..done]` and `dy_out[1..done]`, and `hx_out[1..hx_done]`,
/// `hy_out[1..hx_done]` where `hx_done = done` (flushing the last vector via
/// lookahead at `done`). Caller fills the short scalar tail.
pub(crate) fn int_sobel_u16_row(
    rows: [&[u8]; 3],
    dx_out: &mut [i16],
    dy_out: &mut [i16],
    hx_out: &mut [u16],
    hy_out: &mut [u16],
    xx0: u16,
    yy0: u16,
    shift: bool,
) -> (usize, usize) {
    // SAFETY: NEON is part of the AArch64 baseline.
    if shift {
        unsafe { int_sobel_u16_row_neon::<true>(rows, dx_out, dy_out, hx_out, hy_out, xx0, yy0) }
    } else {
        unsafe { int_sobel_u16_row_neon::<false>(rows, dx_out, dy_out, hx_out, hy_out, xx0, yy0) }
    }
}

#[target_feature(enable = "neon")]
unsafe fn int_sobel_u16_row_neon<const SHIFT: bool>(
    rows: [&[u8]; 3],
    dx_out: &mut [i16],
    dy_out: &mut [i16],
    hx_out: &mut [u16],
    hy_out: &mut [u16],
    xx0: u16,
    yy0: u16,
) -> (usize, usize) {
    let width = rows[1]
        .len()
        .min(rows[0].len())
        .min(rows[2].len())
        .min(dx_out.len())
        .min(dy_out.len())
        .min(hx_out.len())
        .min(hy_out.len());
    if width < 10 {
        return (1, 1);
    }
    let load = |row: &[u8], at: usize| -> int16x8_t {
        // SAFETY: caller ensures `at + 8 <= width <= row.len()`.
        vreinterpretq_s16_u16(vmovl_u8(unsafe { vld1_u8(row.as_ptr().add(at)) }))
    };
    let init_u16 = |v: u16| -> uint16x8_t {
        let arr = [0u16, 0, 0, 0, 0, 0, 0, v];
        // SAFETY: `arr` holds 8 lanes.
        unsafe { vld1q_u16(arr.as_ptr()) }
    };
    let h_at = |c: usize| -> i16 {
        i16::from(rows[0][c]) + 2 * i16::from(rows[1][c]) + i16::from(rows[2][c])
    };
    let v_at = |c: usize| -> i16 { i16::from(rows[2][c]) - i16::from(rows[0][c]) };
    let ph_arr = [0i16, 0, 0, 0, 0, 0, h_at(0), h_at(1)];
    let pv_arr = [0i16, 0, 0, 0, 0, 0, v_at(0), v_at(1)];
    // SAFETY: `ph_arr` and `pv_arr` hold 8 lanes.
    let mut ph = unsafe { vld1q_s16(ph_arr.as_ptr()) };
    let mut pv = unsafe { vld1q_s16(pv_arr.as_ptr()) };
    let v3 = vdupq_n_u16(3);
    let v255 = vdupq_n_u16(255);
    let dxp = dx_out.as_mut_ptr();
    let dyp = dy_out.as_mut_ptr();
    let hxp = hx_out.as_mut_ptr();
    let hyp = hy_out.as_mut_ptr();

    let mut prev_xx = init_u16(xx0);
    let mut prev_yy = init_u16(yy0);
    let mut cur_xx = vdupq_n_u16(0);
    let mut cur_yy = vdupq_n_u16(0);
    let mut has_cur = false;
    let mut x = 1usize;
    let mut hx_done = 1usize;
    while x + 8 < width {
        let n0 = load(rows[0], x + 1);
        let n1 = load(rows[1], x + 1);
        let n2 = load(rows[2], x + 1);
        // Separable integer Sobel:
        //   h[c] = r0[c] + 2*r1[c] + r2[c]  =>  dx[c] = h[c+1] - h[c-1]
        //   v[c] = r2[c] - r0[c]            =>  dy[c] = v[c-1] + 2*v[c] + v[c+1]
        let h = vaddq_s16(vaddq_s16(n0, n2), vshlq_n_s16::<1>(n1));
        let v = vsubq_s16(n2, n0);
        let dx = vsubq_s16(h, vextq_s16::<6>(ph, h));
        let dy = vaddq_s16(
            vaddq_s16(vextq_s16::<6>(pv, v), v),
            vshlq_n_s16::<1>(vextq_s16::<7>(pv, v)),
        );
        ph = h;
        pv = v;

        let (adx, ady) = if SHIFT {
            // `u = (|d| + 3) >> 2` lies in `0..=255` and satisfies `16 * u^2 >= d^2`.
            (
                vshrq_n_u16::<2>(vaddq_u16(vreinterpretq_u16_s16(vabsq_s16(dx)), v3)),
                vshrq_n_u16::<2>(vaddq_u16(vreinterpretq_u16_s16(vabsq_s16(dy)), v3)),
            )
        } else {
            // Unshifted `min(|d|, 255)` gives exact `d^2` up to `65_025` with zero inflation.
            (
                vminq_u16(vreinterpretq_u16_s16(vabsq_s16(dx)), v255),
                vminq_u16(vreinterpretq_u16_s16(vabsq_s16(dy)), v255),
            )
        };
        let xx = vmulq_u16(adx, adx);
        let yy = vmulq_u16(ady, ady);

        // SAFETY: `x + 8 < width <= all output slice lengths`.
        unsafe {
            vst1q_s16(dxp.add(x), dx);
            vst1q_s16(dyp.add(x), dy);
        }
        if has_cur {
            let hx = vqaddq_u16(
                vqaddq_u16(vextq_u16::<7>(prev_xx, cur_xx), cur_xx),
                vextq_u16::<1>(cur_xx, xx),
            );
            let hy = vqaddq_u16(
                vqaddq_u16(vextq_u16::<7>(prev_yy, cur_yy), cur_yy),
                vextq_u16::<1>(cur_yy, yy),
            );
            // SAFETY: `hx_done == x - 8` and `x < width`.
            unsafe {
                vst1q_u16(hxp.add(hx_done), hx);
                vst1q_u16(hyp.add(hx_done), hy);
            }
            hx_done += 8;
            prev_xx = cur_xx;
            prev_yy = cur_yy;
        }
        cur_xx = xx;
        cur_yy = yy;
        has_cur = true;
        x += 8;
    }
    if has_cur && x < width {
        // Compute one scalar lookahead pixel at `x` so the trailing 8-lane
        // `cur_xx`/`cur_yy` vector is flushed in NEON instead of scalar.
        let xl = x - 1;
        let xr = if x + 1 < width { x + 1 } else { x - 1 };
        let d0 = i32::from(rows[0][xr]) - i32::from(rows[0][xl]);
        let d1 = i32::from(rows[1][xr]) - i32::from(rows[1][xl]);
        let d2 = i32::from(rows[2][xr]) - i32::from(rows[2][xl]);
        let gx = (d0 + d2 + 2 * d1) as i16;
        let above = i32::from(rows[0][xl]) + 2 * i32::from(rows[0][x]) + i32::from(rows[0][xr]);
        let below = i32::from(rows[2][xl]) + 2 * i32::from(rows[2][x]) + i32::from(rows[2][xr]);
        let gy = (below - above) as i16;
        let sq = |d: i16| -> u16 {
            let a = if SHIFT {
                (d.unsigned_abs() + 3) >> 2
            } else {
                d.unsigned_abs().min(255)
            };
            a * a
        };
        let next_xx = vdupq_n_u16(sq(gx));
        let next_yy = vdupq_n_u16(sq(gy));
        let hx = vqaddq_u16(
            vqaddq_u16(vextq_u16::<7>(prev_xx, cur_xx), cur_xx),
            vextq_u16::<1>(cur_xx, next_xx),
        );
        let hy = vqaddq_u16(
            vqaddq_u16(vextq_u16::<7>(prev_yy, cur_yy), cur_yy),
            vextq_u16::<1>(cur_yy, next_yy),
        );
        // SAFETY: `hx_done + 8 == x < width`.
        unsafe {
            vst1q_u16(hxp.add(hx_done), hx);
            vst1q_u16(hyp.add(hx_done), hy);
        }
        hx_done += 8;
    }
    (x, hx_done)
}

/// 8-lane `u16` vertical 3-sum diagonal prefilter (`A_sat >= t_u16 && C_sat >= t_u16`).
///
/// Only chunks passing the diagonal bound (~5-10% of image) compute the exact
/// 3x3 integer `(A, B, C)` from the L1-resident `dx`/`dy` rows and evaluate
/// the determinant + approximate response, appending passing `(x, approx)`
/// pairs to `out_cands`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn int_reach_scan_u16_row(
    hx: [&[u16]; 3],
    hy: [&[u16]; 3],
    dx: [&[i16]; 3],
    dy: [&[i16]; 3],
    bx0: usize,
    n: usize,
    t_u16: u16,
    t_f_int: f32,
    s2: f32,
    approx_thresh: f32,
    shift: bool,
    out_cands: &mut alloc::vec::Vec<(u32, f32)>,
) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    if shift {
        unsafe {
            int_reach_scan_u16_row_neon::<true>(
                hx,
                hy,
                dx,
                dy,
                bx0,
                n,
                t_u16,
                t_f_int,
                s2,
                approx_thresh,
                out_cands,
            )
        }
    } else {
        unsafe {
            int_reach_scan_u16_row_neon::<false>(
                hx,
                hy,
                dx,
                dy,
                bx0,
                n,
                t_u16,
                t_f_int,
                s2,
                approx_thresh,
                out_cands,
            )
        }
    }
}

#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "neon")]
unsafe fn int_reach_scan_u16_row_neon<const SHIFT: bool>(
    hx: [&[u16]; 3],
    hy: [&[u16]; 3],
    dx: [&[i16]; 3],
    dy: [&[i16]; 3],
    bx0: usize,
    n: usize,
    t_u16: u16,
    t_f_int: f32,
    s2: f32,
    approx_thresh: f32,
    out_cands: &mut alloc::vec::Vec<(u32, f32)>,
) -> usize {
    let width = hx[0]
        .len()
        .min(hx[1].len())
        .min(hx[2].len())
        .min(hy[0].len())
        .min(hy[1].len())
        .min(hy[2].len())
        .min(dx[0].len())
        .min(dx[1].len())
        .min(dx[2].len())
        .min(dy[0].len())
        .min(dy[1].len())
        .min(dy[2].len());
    if bx0 == 0 || n < 8 || bx0 + 11 > width {
        return 0;
    }
    let limit = n.min(width.saturating_sub(bx0 + 3));
    let k = limit / 8 * 8;
    if k == 0 {
        return 0;
    }
    let (x0p, x1p, x2p) = (hx[0].as_ptr(), hx[1].as_ptr(), hx[2].as_ptr());
    let (y0p, y1p, y2p) = (hy[0].as_ptr(), hy[1].as_ptr(), hy[2].as_ptr());
    let dxp = [dx[0].as_ptr(), dx[1].as_ptr(), dx[2].as_ptr()];
    let dyp = [dy[0].as_ptr(), dy[1].as_ptr(), dy[2].as_ptr()];
    let vt = vdupq_n_u16(t_u16);
    let v_tf = vdupq_n_f32(t_f_int);
    let (v_rel, v_abs, v_grow) = if SHIFT {
        (vdupq_n_f32(2e-3), vdupq_n_f32(256.0), vdupq_n_f32(1.004))
    } else {
        (vdupq_n_f32(1e-4), vdupq_n_f32(4.0), vdupq_n_f32(1.0005))
    };
    let v_zero = vdupq_n_f32(0.0);
    let v_s2 = vdupq_n_f32(s2);
    let v_half = vdupq_n_f32(0.5);
    let v_four = vdupq_n_f32(4.0);
    let v_athresh = vdupq_n_f32(approx_thresh);

    let eval4 = |base: usize,
                 m4: uint16x4_t,
                 ax4: uint16x4_t,
                 cy4: uint16x4_t,
                 out_cands: &mut alloc::vec::Vec<(u32, f32)>| {
        let (af, bf, cf) = if !SHIFT && vmaxv_u16(vmax_u16(ax4, cy4)) < 65_025 {
            // Every pixel in all four 3x3 windows had `|dx|, |dy| < 255` and no
            // `vqaddq_u16` saturated, so `ax4` and `cy4` are already the exact
            // 3x3 sums `A` and `C`: only `B = sum dx*dy` needs accumulation (9
            // `vmlal_s16` instead of 27).
            let mut b = vdupq_n_s32(0);
            for r in 0..3 {
                let rx = dxp[r];
                let ry = dyp[r];
                // SAFETY: `base >= 1` and `base + 7 <= width`.
                unsafe {
                    let x8 = vld1q_s16(rx.add(base - 1));
                    let y8 = vld1q_s16(ry.add(base - 1));
                    let xl = vget_low_s16(x8);
                    let xc = vget_low_s16(vextq_s16::<1>(x8, x8));
                    let xr = vget_low_s16(vextq_s16::<2>(x8, x8));
                    let yl = vget_low_s16(y8);
                    let yc = vget_low_s16(vextq_s16::<1>(y8, y8));
                    let yr = vget_low_s16(vextq_s16::<2>(y8, y8));
                    b = vmlal_s16(b, xl, yl);
                    b = vmlal_s16(b, xc, yc);
                    b = vmlal_s16(b, xr, yr);
                }
            }
            (
                vcvtq_f32_u32(vmovl_u16(ax4)),
                vcvtq_f32_s32(b),
                vcvtq_f32_u32(vmovl_u16(cy4)),
            )
        } else {
            let mut a = vdupq_n_s32(0);
            let mut b = vdupq_n_s32(0);
            let mut c = vdupq_n_s32(0);
            for r in 0..3 {
                let rx = dxp[r];
                let ry = dyp[r];
                // SAFETY: `base >= 1` and `base + 7 <= width` (`at + 4 + 7 = at + 11 <= width`).
                unsafe {
                    let x8 = vld1q_s16(rx.add(base - 1));
                    let y8 = vld1q_s16(ry.add(base - 1));
                    let xl = vget_low_s16(x8);
                    let xc = vget_low_s16(vextq_s16::<1>(x8, x8));
                    let xr = vget_low_s16(vextq_s16::<2>(x8, x8));
                    let yl = vget_low_s16(y8);
                    let yc = vget_low_s16(vextq_s16::<1>(y8, y8));
                    let yr = vget_low_s16(vextq_s16::<2>(y8, y8));
                    a = vmlal_s16(a, xl, xl);
                    a = vmlal_s16(a, xc, xc);
                    a = vmlal_s16(a, xr, xr);
                    b = vmlal_s16(b, xl, yl);
                    b = vmlal_s16(b, xc, yc);
                    b = vmlal_s16(b, xr, yr);
                    c = vmlal_s16(c, yl, yl);
                    c = vmlal_s16(c, yc, yc);
                    c = vmlal_s16(c, yr, yr);
                }
            }
            (vcvtq_f32_s32(a), vcvtq_f32_s32(b), vcvtq_f32_s32(c))
        };
        let eps = vaddq_f32(vmulq_f32(vaddq_f32(af, cf), v_rel), v_abs);
        let t_lo = vsubq_f32(v_tf, eps);
        let p = vsubq_f32(af, t_lo);
        let q = vsubq_f32(cf, t_lo);
        let det_ok = vandq_u32(
            vandq_u32(vcgtq_f32(p, v_zero), vcgtq_f32(q, v_zero)),
            vcgeq_f32(vmulq_f32(vmulq_f32(p, q), v_grow), vmulq_f32(bf, bf)),
        );
        let pass = vandq_u32(vmovl_u16(m4), det_ok);
        if vmaxvq_u32(pass) != 0 {
            let as_ = vmulq_f32(af, v_s2);
            let bs_ = vmulq_f32(bf, v_s2);
            let cs_ = vmulq_f32(cf, v_s2);
            let diff = vsubq_f32(as_, cs_);
            let disc = vsqrtq_f32(vaddq_f32(
                vmulq_f32(diff, diff),
                vmulq_f32(v_four, vmulq_f32(bs_, bs_)),
            ));
            let approx = vmulq_f32(v_half, vsubq_f32(vaddq_f32(as_, cs_), disc));
            let keep = vandq_u32(pass, vcgtq_f32(approx, v_athresh));
            if vmaxvq_u32(keep) != 0 {
                let mut km = [0u32; 4];
                let mut av = [0.0f32; 4];
                // SAFETY: `km` and `av` each hold 4 lanes.
                unsafe {
                    vst1q_u32(km.as_mut_ptr(), keep);
                    vst1q_f32(av.as_mut_ptr(), approx);
                }
                for lane in 0..4 {
                    if km[lane] != 0 {
                        out_cands.push(((base + lane) as u32, av[lane]));
                    }
                }
            }
        }
    };

    let mut i = 0usize;
    while i + 16 <= k {
        let at0 = bx0 + i;
        let at1 = at0 + 8;
        // SAFETY: `at1 + 8 <= width - 1 < width`.
        let (ax0, cy0, ax1, cy1) = unsafe {
            let ax0 = vqaddq_u16(
                vqaddq_u16(vld1q_u16(x0p.add(at0)), vld1q_u16(x1p.add(at0))),
                vld1q_u16(x2p.add(at0)),
            );
            let cy0 = vqaddq_u16(
                vqaddq_u16(vld1q_u16(y0p.add(at0)), vld1q_u16(y1p.add(at0))),
                vld1q_u16(y2p.add(at0)),
            );
            let ax1 = vqaddq_u16(
                vqaddq_u16(vld1q_u16(x0p.add(at1)), vld1q_u16(x1p.add(at1))),
                vld1q_u16(x2p.add(at1)),
            );
            let cy1 = vqaddq_u16(
                vqaddq_u16(vld1q_u16(y0p.add(at1)), vld1q_u16(y1p.add(at1))),
                vld1q_u16(y2p.add(at1)),
            );
            (ax0, cy0, ax1, cy1)
        };
        let mask0 = vandq_u16(vcgeq_u16(ax0, vt), vcgeq_u16(cy0, vt));
        let mask1 = vandq_u16(vcgeq_u16(ax1, vt), vcgeq_u16(cy1, vt));
        if vmaxvq_u16(vorrq_u16(mask0, mask1)) != 0 {
            if vmaxvq_u16(mask0) != 0 {
                let m_lo = vget_low_u16(mask0);
                if vmaxv_u16(m_lo) != 0 {
                    eval4(at0, m_lo, vget_low_u16(ax0), vget_low_u16(cy0), out_cands);
                }
                let m_hi = vget_high_u16(mask0);
                if vmaxv_u16(m_hi) != 0 {
                    eval4(
                        at0 + 4,
                        m_hi,
                        vget_high_u16(ax0),
                        vget_high_u16(cy0),
                        out_cands,
                    );
                }
            }
            if vmaxvq_u16(mask1) != 0 {
                let m_lo = vget_low_u16(mask1);
                if vmaxv_u16(m_lo) != 0 {
                    eval4(at1, m_lo, vget_low_u16(ax1), vget_low_u16(cy1), out_cands);
                }
                let m_hi = vget_high_u16(mask1);
                if vmaxv_u16(m_hi) != 0 {
                    eval4(
                        at1 + 4,
                        m_hi,
                        vget_high_u16(ax1),
                        vget_high_u16(cy1),
                        out_cands,
                    );
                }
            }
        }
        i += 16;
    }
    while i < k {
        let at = bx0 + i;
        // SAFETY: `at + 8 <= width - 1 < width`.
        let (ax, cy) = unsafe {
            let ax = vqaddq_u16(
                vqaddq_u16(vld1q_u16(x0p.add(at)), vld1q_u16(x1p.add(at))),
                vld1q_u16(x2p.add(at)),
            );
            let cy = vqaddq_u16(
                vqaddq_u16(vld1q_u16(y0p.add(at)), vld1q_u16(y1p.add(at))),
                vld1q_u16(y2p.add(at)),
            );
            (ax, cy)
        };
        let mask = vandq_u16(vcgeq_u16(ax, vt), vcgeq_u16(cy, vt));
        if vmaxvq_u16(mask) != 0 {
            let m_lo = vget_low_u16(mask);
            if vmaxv_u16(m_lo) != 0 {
                eval4(at, m_lo, vget_low_u16(ax), vget_low_u16(cy), out_cands);
            }
            let m_hi = vget_high_u16(mask);
            if vmaxv_u16(m_hi) != 0 {
                eval4(
                    at + 4,
                    m_hi,
                    vget_high_u16(ax),
                    vget_high_u16(cy),
                    out_cands,
                );
            }
        }
        i += 8;
    }
    k
}

/// Exact 3x3 block-3 minimum-eigenvalue sums `[sum_xx, sum_xy, sum_yy]` at an
/// interior point `(x, y)` where `x >= 2 && x + 6 <= row.len()` for all five
/// rows `[y-2, y-1, y, y+1, y+2]`, bit-identical to the scalar `exact_response_at`
/// path (no fused multiply-add; identical IEEE-754 evaluation order).
pub(crate) fn exact_interior_sums(rows: [&[u8]; 5], x: usize, s1: f32) -> [f32; 3] {
    // SAFETY: NEON is baseline on AArch64; caller checks `x >= 2 && x + 6 <= width`.
    unsafe { exact_interior_sums_neon(rows, x, s1) }
}

#[target_feature(enable = "neon")]
unsafe fn exact_interior_sums_neon(rows: [&[u8]; 5], x: usize, s1: f32) -> [f32; 3] {
    let vs1 = vdupq_n_f32(s1);
    let vs2 = vdupq_n_f32(s1 * 2.0);
    let mut diffs = [vdupq_n_s32(0); 5];
    let mut s_rows = [vdupq_n_f32(0.0); 5];
    for i in 0..5 {
        // SAFETY: `x >= 2` and `x + 6 <= rows[i].len()`, so `x - 2..x + 6` is 8 in-bounds bytes.
        let u16v = unsafe { vmovl_u8(vld1_u8(rows[i].as_ptr().add(x - 2))) };
        let l_u32 = vmovl_u16(vget_low_u16(u16v));
        let m_u32 = vmovl_u16(vget_low_u16(vextq_u16::<1>(u16v, u16v)));
        let r_u32 = vmovl_u16(vget_low_u16(vextq_u16::<2>(u16v, u16v)));
        diffs[i] = vsubq_s32(vreinterpretq_s32_u32(r_u32), vreinterpretq_s32_u32(l_u32));
        let lf = vcvtq_f32_u32(l_u32);
        let mf = vcvtq_f32_u32(m_u32);
        let rf = vcvtq_f32_u32(r_u32);
        s_rows[i] = vaddq_f32(
            vaddq_f32(vmulq_f32(lf, vs1), vmulq_f32(mf, vs2)),
            vmulq_f32(rf, vs1),
        );
    }
    let mut row_sums = [[0.0f64; 3]; 3];
    for ri in 0..3 {
        let d02 = vcvtq_f32_s32(vaddq_s32(diffs[ri], diffs[ri + 2]));
        let d1 = vcvtq_f32_s32(diffs[ri + 1]);
        let dx = vaddq_f32(vmulq_f32(d02, vs1), vmulq_f32(d1, vs2));
        let dy = vsubq_f32(s_rows[ri + 2], s_rows[ri]);
        let xx = vmulq_f32(dx, dx);
        let xy = vmulq_f32(dx, dy);
        let yy = vmulq_f32(dy, dy);
        let sum3 = |v: float32x4_t| {
            (f64::from(vgetq_lane_f32::<0>(v)) + f64::from(vgetq_lane_f32::<1>(v)))
                + f64::from(vgetq_lane_f32::<2>(v))
        };
        row_sums[0][ri] = sum3(xx);
        row_sums[1][ri] = sum3(xy);
        row_sums[2][ri] = sum3(yy);
    }
    [
        ((row_sums[0][0] + row_sums[0][1]) + row_sums[0][2]) as f32,
        ((row_sums[1][0] + row_sums[1][1]) + row_sums[1][2]) as f32,
        ((row_sums[2][0] + row_sums[2][1]) + row_sums[2][2]) as f32,
    ]
}

pub(crate) fn column_response(
    sums: [&mut [f64]; 3],
    added: [&[f64]; 3],
    removed: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { column_response_neon(sums, added, removed, measure, dst) }
}

pub(crate) fn row_sums_bs3(ext: &[f32], out: &mut [f64]) -> usize {
    let n = out.len();
    if n == 0 || ext.len() < n + 2 {
        return 0;
    }
    // SAFETY: NEON is part of the AArch64 baseline; `ext` holds `n + 2` values.
    unsafe { row_sums_bs3_neon(ext, out) }
}

#[target_feature(enable = "neon")]
unsafe fn row_sums_bs3_neon(ext: &[f32], out: &mut [f64]) -> usize {
    let n = out.len();
    let k = n / 4 * 4;
    if k == 0 {
        return 0;
    }
    let ep = ext.as_ptr();
    let dp = out.as_mut_ptr();
    // SAFETY: `k >= 4` and `ext.len() >= n + 2 >= k + 2 >= 6`.
    unsafe {
        let f_init = vld1q_f32(ep);
        let mut p_lo = vcvt_f64_f32(vget_low_f32(f_init));
        let mut p_hi = vcvt_high_f64_f32(f_init);
        let mut i = 0;
        while i + 4 < k {
            let f_next = vld1q_f32(ep.add(i + 4));
            let n_lo = vcvt_f64_f32(vget_low_f32(f_next));
            let n_hi = vcvt_high_f64_f32(f_next);
            let a1 = vextq_f64::<1>(p_lo, p_hi);
            let lo = vaddq_f64(vaddq_f64(p_lo, a1), p_hi);
            let b1 = vextq_f64::<1>(p_hi, n_lo);
            let hi = vaddq_f64(vaddq_f64(p_hi, b1), n_lo);
            vst1q_f64(dp.add(i), lo);
            vst1q_f64(dp.add(i + 2), hi);
            p_lo = n_lo;
            p_hi = n_hi;
            i += 4;
        }
        let n_lo = vcvt_f64_f32(vld1_f32(ep.add(k)));
        let a1 = vextq_f64::<1>(p_lo, p_hi);
        let lo = vaddq_f64(vaddq_f64(p_lo, a1), p_hi);
        let b1 = vextq_f64::<1>(p_hi, n_lo);
        let hi = vaddq_f64(vaddq_f64(p_hi, b1), n_lo);
        vst1q_f64(dp.add(i), lo);
        vst1q_f64(dp.add(i + 2), hi);
    }
    k
}

pub(crate) fn widen_differences(leaving: &[f32], entering: &[f32], out: &mut [f64]) -> usize {
    let n = out.len();
    if n == 0 || leaving.len() < n || entering.len() < n {
        return 0;
    }
    // SAFETY: NEON is part of the AArch64 baseline; all slices hold `n` values.
    unsafe { widen_differences_neon(leaving, entering, out) }
}

#[target_feature(enable = "neon")]
unsafe fn widen_differences_neon(leaving: &[f32], entering: &[f32], out: &mut [f64]) -> usize {
    let n = out.len();
    let k = n / 4 * 4;
    let lp = leaving.as_ptr();
    let rp = entering.as_ptr();
    let dp = out.as_mut_ptr();
    let mut i = 0;
    while i < k {
        // SAFETY: `i + 4 <= k <= n`, inside all three slices.
        unsafe {
            let l = vld1q_f32(lp.add(i));
            let r = vld1q_f32(rp.add(i));
            vst1q_f64(
                dp.add(i),
                vsubq_f64(vcvt_f64_f32(vget_low_f32(r)), vcvt_f64_f32(vget_low_f32(l))),
            );
            vst1q_f64(
                dp.add(i + 2),
                vsubq_f64(vcvt_high_f64_f32(r), vcvt_high_f64_f32(l)),
            );
        }
        i += 4;
    }
    k
}

pub(crate) fn column_response_bs3(
    r0: [&[f64]; 3],
    r1: [&[f64]; 3],
    r2: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { column_response_bs3_neon(r0, r1, r2, measure, dst) }
}

#[target_feature(enable = "neon")]
unsafe fn column_response_bs3_neon(
    r0: [&[f64]; 3],
    r1: [&[f64]; 3],
    r2: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    let n = dst.len().min(
        r0.iter()
            .chain(&r1)
            .chain(&r2)
            .map(|v| v.len())
            .min()
            .unwrap_or(0),
    );
    let half = vdupq_n_f32(0.5);
    #[inline(always)]
    fn sum3_4(a: &[f64], b: &[f64], c: &[f64], x: usize) -> float32x4_t {
        // SAFETY: `x + 4 <= n`, inside all three slices; NEON is the AArch64 baseline.
        unsafe {
            let lo = vaddq_f64(
                vaddq_f64(vld1q_f64(a.as_ptr().add(x)), vld1q_f64(b.as_ptr().add(x))),
                vld1q_f64(c.as_ptr().add(x)),
            );
            let hi = vaddq_f64(
                vaddq_f64(
                    vld1q_f64(a.as_ptr().add(x + 2)),
                    vld1q_f64(b.as_ptr().add(x + 2)),
                ),
                vld1q_f64(c.as_ptr().add(x + 2)),
            );
            vcombine_f32(vcvt_f32_f64(lo), vcvt_f32_f64(hi))
        }
    }
    let mut x = 0;
    while x + 4 <= n {
        let (a, b, c) = (
            sum3_4(r0[0], r1[0], r2[0], x),
            sum3_4(r0[1], r1[1], r2[1], x),
            sum3_4(r0[2], r1[2], r2[2], x),
        );
        let response = match measure {
            CornerMeasure::MinEigenValue => {
                let (a, c) = (vmulq_f32(a, half), vmulq_f32(c, half));
                let t = vsubq_f32(a, c);
                vsubq_f32(
                    vaddq_f32(a, c),
                    vsqrtq_f32(vaddq_f32(vmulq_f32(t, t), vmulq_f32(b, b))),
                )
            }
            CornerMeasure::Harris { k } => {
                let ac = vaddq_f32(a, c);
                vsubq_f32(
                    vsubq_f32(vmulq_f32(a, c), vmulq_f32(b, b)),
                    vmulq_f32(vmulq_f32(vdupq_n_f32(k), ac), ac),
                )
            }
        };
        // SAFETY: `x + 4 <= n <= dst.len()`.
        unsafe { vst1q_f32(dst.as_mut_ptr().add(x), response) };
        x += 4;
    }
    x
}

/// Eight pixels a step with a sliding window: each row is loaded and widened
/// once per pixel (3 loads instead of 8), and the `s1`-scaled values of rows 0
/// and 2 are reused across the 3-tap horizontal filter via `vextq_f32`.
#[target_feature(enable = "neon")]
unsafe fn cov_row_neon(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
    let width = rows[1].len();
    if width < 10 || !(scale.abs() >= 1e-30 && scale.abs() <= 1e30) {
        return 1;
    }
    let [cxx, cxy, cyy] = outputs;
    let (s1, s2) = (vdupq_n_f32(scale), vdupq_n_f32(scale * 2.0));
    let load = |row: &[u8], at: usize| -> int16x8_t {
        let bytes = &row[at..at + 8];
        // SAFETY: `bytes` holds 8 bytes.
        vreinterpretq_s16_u16(vmovl_u8(unsafe { vld1_u8(bytes.as_ptr()) }))
    };
    let init_i16 = |row: &[u8]| -> int16x8_t {
        let arr = [0i16, 0, 0, 0, 0, 0, i16::from(row[0]), i16::from(row[1])];
        // SAFETY: `arr` holds 8 lanes.
        unsafe { vld1q_s16(arr.as_ptr()) }
    };
    let init_s1 = |row: &[u8]| -> float32x4_t {
        let arr = [
            0.0f32,
            0.0,
            f32::from(row[0]) * scale,
            f32::from(row[1]) * scale,
        ];
        // SAFETY: `arr` holds 4 lanes.
        unsafe { vld1q_f32(arr.as_ptr()) }
    };
    let store = |out: &mut [f32], x: usize, v: [float32x4_t; 2]| {
        let lanes = &mut out[x..x + 8];
        // SAFETY: `lanes` holds 8 floats.
        unsafe {
            vst1q_f32(lanes.as_mut_ptr(), v[0]);
            vst1q_f32(lanes.as_mut_ptr().add(4), v[1]);
        }
    };
    let mut p0_i16 = init_i16(rows[0]);
    let mut p1_i16 = init_i16(rows[1]);
    let mut p2_i16 = init_i16(rows[2]);
    let mut p0_s1_hi = init_s1(rows[0]);
    let mut p2_s1_hi = init_s1(rows[2]);
    let mut x = 1;
    while x + 8 < width {
        let n0 = load(rows[0], x + 1);
        let n1 = load(rows[1], x + 1);
        let n2 = load(rows[2], x + 1);
        let l0 = vextq_s16::<6>(p0_i16, n0);
        let l1 = vextq_s16::<6>(p1_i16, n1);
        let l2 = vextq_s16::<6>(p2_i16, n2);
        let outer = to_f32(vaddq_s16(vsubq_s16(n0, l0), vsubq_s16(n2, l2)));
        let inner = to_f32(vsubq_s16(n1, l1));
        p0_i16 = n0;
        p1_i16 = n1;
        p2_i16 = n2;

        let r0_f = to_f32(n0);
        let r0_s1 = [vmulq_f32(r0_f[0], s1), vmulq_f32(r0_f[1], s1)];
        let r2_f = to_f32(n2);
        let r2_s1 = [vmulq_f32(r2_f[0], s1), vmulq_f32(r2_f[1], s1)];

        let a_l0 = vextq_f32::<2>(p0_s1_hi, r0_s1[0]);
        let a_l1 = vextq_f32::<2>(r0_s1[0], r0_s1[1]);
        let a_c0 = vextq_f32::<3>(p0_s1_hi, r0_s1[0]);
        let a_c1 = vextq_f32::<3>(r0_s1[0], r0_s1[1]);
        let above = [
            vaddq_f32(vaddq_f32(a_l0, vaddq_f32(a_c0, a_c0)), r0_s1[0]),
            vaddq_f32(vaddq_f32(a_l1, vaddq_f32(a_c1, a_c1)), r0_s1[1]),
        ];
        p0_s1_hi = r0_s1[1];

        let b_l0 = vextq_f32::<2>(p2_s1_hi, r2_s1[0]);
        let b_l1 = vextq_f32::<2>(r2_s1[0], r2_s1[1]);
        let b_c0 = vextq_f32::<3>(p2_s1_hi, r2_s1[0]);
        let b_c1 = vextq_f32::<3>(r2_s1[0], r2_s1[1]);
        let below = [
            vaddq_f32(vaddq_f32(b_l0, vaddq_f32(b_c0, b_c0)), r2_s1[0]),
            vaddq_f32(vaddq_f32(b_l1, vaddq_f32(b_c1, b_c1)), r2_s1[1]),
        ];
        p2_s1_hi = r2_s1[1];

        let dx = [
            vaddq_f32(vmulq_f32(outer[0], s1), vmulq_f32(inner[0], s2)),
            vaddq_f32(vmulq_f32(outer[1], s1), vmulq_f32(inner[1], s2)),
        ];
        let dy = [vsubq_f32(below[0], above[0]), vsubq_f32(below[1], above[1])];
        store(cxx, x, [vmulq_f32(dx[0], dx[0]), vmulq_f32(dx[1], dx[1])]);
        store(cxy, x, [vmulq_f32(dx[0], dy[0]), vmulq_f32(dx[1], dy[1])]);
        store(cyy, x, [vmulq_f32(dy[0], dy[0]), vmulq_f32(dy[1], dy[1])]);
        x += 8;
    }
    x
}

/// Four outputs a step: per product, two 2-lane `f64` column sums gain the
/// new row sums, narrow to `f32` for the response, and lose the oldest row
/// sums (the scalar order); the response in 4 `f32` lanes.
#[target_feature(enable = "neon")]
unsafe fn column_response_neon(
    sums: [&mut [f64]; 3],
    added: [&[f64]; 3],
    removed: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    let [sxx, sxy, syy] = sums;
    let n = dst.len().min(sxx.len()).min(sxy.len()).min(syy.len()).min(
        added
            .iter()
            .chain(&removed)
            .map(|v| v.len())
            .min()
            .unwrap_or(0),
    );
    let half = vdupq_n_f32(0.5);
    // One product's 4 outputs: its column sums updated, the new sums as f32.
    #[inline(always)]
    fn channel(sums: &mut [f64], add: &[f64], rem: &[f64], x: usize) -> float32x4_t {
        let (s, a, r) = (&mut sums[x..x + 4], &add[x..x + 4], &rem[x..x + 4]);
        // SAFETY: each slice holds 4 doubles; NEON is the AArch64 baseline.
        unsafe {
            let lo = vaddq_f64(vld1q_f64(s.as_ptr()), vld1q_f64(a.as_ptr()));
            let hi = vaddq_f64(vld1q_f64(s.as_ptr().add(2)), vld1q_f64(a.as_ptr().add(2)));
            vst1q_f64(s.as_mut_ptr(), vsubq_f64(lo, vld1q_f64(r.as_ptr())));
            vst1q_f64(
                s.as_mut_ptr().add(2),
                vsubq_f64(hi, vld1q_f64(r.as_ptr().add(2))),
            );
            vcombine_f32(vcvt_f32_f64(lo), vcvt_f32_f64(hi))
        }
    }
    let mut x = 0;
    while x + 4 <= n {
        let (a, b, c) = (
            channel(sxx, added[0], removed[0], x),
            channel(sxy, added[1], removed[1], x),
            channel(syy, added[2], removed[2], x),
        );
        let response = match measure {
            CornerMeasure::MinEigenValue => {
                let (a, c) = (vmulq_f32(a, half), vmulq_f32(c, half));
                let t = vsubq_f32(a, c);
                vsubq_f32(
                    vaddq_f32(a, c),
                    vsqrtq_f32(vaddq_f32(vmulq_f32(t, t), vmulq_f32(b, b))),
                )
            }
            CornerMeasure::Harris { k } => {
                let ac = vaddq_f32(a, c);
                vsubq_f32(
                    vsubq_f32(vmulq_f32(a, c), vmulq_f32(b, b)),
                    vmulq_f32(vmulq_f32(vdupq_n_f32(k), ac), ac),
                )
            }
        };
        let out = &mut dst[x..x + 4];
        // SAFETY: `out` holds 4 floats.
        unsafe { vst1q_f32(out.as_mut_ptr(), response) };
        x += 4;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::{column_response_scalar, cov_row_scalar};

    fn bytes(n: usize, seed: u64) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect()
    }

    /// Doubles with fractions, so the narrowing to `f32` rounds.
    fn doubles(n: usize, seed: u64) -> Vec<f64> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state % 4_000_000) as f64 / 7.0
            })
            .collect()
    }

    /// The NEON derivative kernel writes `1..done`, the scalar pass finishes
    /// the row, and the row equals the scalar row (column 0 is scalar, as in
    /// `cov_row`). Covers odd widths and tails.
    #[test]
    fn neon_good_features_matches_scalar_cov_row() {
        crate::accel::conform(
            "eidos.features.good_features",
            daedalus_accel::Backend::Neon64,
            || {
                let mut covered = 0;
                for width in [3usize, 4, 9, 13, 17, 33, 35, 41, 67] {
                    for (seed, scale) in [(1u64, 1.0f32 / 12.0), (2, 0.25), (3, 1.0 / 3.0)] {
                        let data: [Vec<u8>; 3] = core::array::from_fn(|i| {
                            bytes(width, seed * 101 + width as u64 + i as u64)
                        });
                        let refs = [&data[0][..], &data[1][..], &data[2][..]];
                        let mut want: [Vec<f32>; 3] = core::array::from_fn(|_| vec![0f32; width]);
                        cov_row_scalar(refs, scale, 0..width, want.each_mut().map(|v| &mut v[..]));
                        let mut got: [Vec<f32>; 3] = core::array::from_fn(|_| vec![0f32; width]);
                        cov_row_scalar(refs, scale, 0..1, got.each_mut().map(|v| &mut v[..]));
                        let done = cov_row(refs, scale, got.each_mut().map(|v| &mut v[..]));
                        assert!(done <= width, "width {width}");
                        covered += done.saturating_sub(1);
                        let tail = done.max(1)..width;
                        cov_row_scalar(refs, scale, tail, got.each_mut().map(|v| &mut v[..]));
                        assert_eq!(got, want, "width {width} seed {seed} done {done}");
                    }
                }
                assert!(covered > 0, "the NEON kernel covered no columns");
            },
        );
    }

    /// The NEON column-sum kernel (4 lanes) with the scalar tail equals the
    /// scalar column responses and sums, for both measures.
    #[test]
    fn neon_good_features_matches_scalar_column_response() {
        crate::accel::conform(
            "eidos.features.good_features",
            daedalus_accel::Backend::Neon64,
            || {
                let mut covered = 0;
                for n in [4usize, 7, 8, 9, 12, 17, 33, 41] {
                    for measure in [
                        CornerMeasure::MinEigenValue,
                        CornerMeasure::Harris { k: 0.04 },
                    ] {
                        for seed in 1..4u64 {
                            let base: [Vec<f64>; 3] =
                                core::array::from_fn(|i| doubles(n, seed + i as u64));
                            let add: [Vec<f64>; 3] =
                                core::array::from_fn(|i| doubles(n, 10 + seed + i as u64));
                            let rem: [Vec<f64>; 3] =
                                core::array::from_fn(|i| doubles(n, 20 + seed + i as u64));
                            let (a, r) = (
                                add.each_ref().map(|v| &v[..]),
                                rem.each_ref().map(|v| &v[..]),
                            );
                            let mut want_sums = base.clone();
                            let mut want = vec![0f32; n];
                            column_response_scalar(
                                want_sums.each_mut().map(|v| &mut v[..]),
                                a,
                                r,
                                measure,
                                &mut want,
                                0,
                            );
                            let mut got_sums = base.clone();
                            let mut got = vec![0f32; n];
                            let done = column_response(
                                got_sums.each_mut().map(|v| &mut v[..]),
                                a,
                                r,
                                measure,
                                &mut got,
                            );
                            assert!(done <= n, "n {n}");
                            covered += done;
                            column_response_scalar(
                                got_sums.each_mut().map(|v| &mut v[..]),
                                a,
                                r,
                                measure,
                                &mut got,
                                done,
                            );
                            assert_eq!(got, want, "n {n} seed {seed} done {done}");
                            assert_eq!(got_sums, want_sums, "sums n {n} seed {seed}");
                        }
                    }
                }
                assert!(covered > 0, "the NEON kernel covered no columns");
            },
        );
    }
}
