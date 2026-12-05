#![allow(unsafe_code)]
//! NEON forms of the guided template's loops (`guided.rs`): the warped
//! template rows, template gradient/Hessian build, the alignment window's
//! bilinear rows with their column sums, fused alignment step, and ZNCC
//! correlation. Every lane takes the scalar code's `f32` operations in their
//! order (no fused multiply-add), so the results are the scalar ones bit for
//! bit.

use core::arch::aarch64::{
    float32x4_t, vaddq_f32, vandq_u32, vcgeq_f32, vcltq_f32, vcvtq_f32_s32, vcvtq_f32_u32,
    vcvtq_u32_f32, vdupq_n_f32, vdupq_n_u32, vextq_f32, vget_high_u16, vget_low_u16, vld1_u8,
    vld1q_f32, vld1q_u32, vminvq_u32, vmlaq_n_u32, vmovl_u8, vmovl_u16, vmulq_f32,
    vreinterpretq_s32_u32, vshrq_n_u32, vst1q_f32, vst1q_u32, vsubq_f32,
};

use super::{LO, REF_SIDE, SIDE, TSIDE};

/// Sums 8 `f32` lanes (two NEON registers) in `0..8` order, matching
/// `[f32; 8].iter().sum()`.
#[inline]
#[target_feature(enable = "neon")]
fn sum8(v: [float32x4_t; 2]) -> f32 {
    let mut a = [0.0f32; SIDE];
    // SAFETY: an eight-element array.
    unsafe {
        vst1q_f32(a.as_mut_ptr(), v[0]);
        vst1q_f32(a.as_mut_ptr().add(4), v[1]);
    }
    a.iter().sum()
}

/// All `TSIDE` warped template rows (see `sample_rows_scalar`): two 4-lane
/// NEON chunks (`0..4`, `4..8`) plus two scalar tail lanes (`8..10`), avoiding
/// overlap gathers; false where any sample leaves the grid.
pub(super) fn sample_rows(
    px: &[u8; REF_SIDE * REF_SIDE],
    x: f32,
    y: f32,
    inverse: [f32; 4],
    out: &mut [f32; TSIDE * TSIDE],
) -> bool {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { sample_rows_neon(px, x, y, inverse, out) }
}

#[target_feature(enable = "neon")]
fn sample_rows_neon(
    px: &[u8; REF_SIDE * REF_SIDE],
    x: f32,
    y: f32,
    inverse: [f32; 4],
    out: &mut [f32; TSIDE * TSIDE],
) -> bool {
    let dx8: [f32; 8] = core::array::from_fn(|i| i as f32 + LO - 1.0);
    // SAFETY: an eight-element array.
    let dxv = unsafe { [vld1q_f32(dx8.as_ptr()), vld1q_f32(dx8.as_ptr().add(4))] };
    let (xs, as_) = (vdupq_n_f32(x), vdupq_n_f32(inverse[0]));
    let (ys, cs) = (vdupq_n_f32(y), vdupq_n_f32(inverse[2]));
    let base_sx = [
        vaddq_f32(xs, vmulq_f32(as_, dxv[0])),
        vaddq_f32(xs, vmulq_f32(as_, dxv[1])),
    ];
    let base_sy = [
        vaddq_f32(ys, vmulq_f32(cs, dxv[0])),
        vaddq_f32(ys, vmulq_f32(cs, dxv[1])),
    ];
    let (zero, one, last) = (
        vdupq_n_f32(0.0),
        vdupq_n_f32(1.0),
        vdupq_n_f32((REF_SIDE - 1) as f32),
    );
    let byte = vdupq_n_u32(0xff);
    let lim = (REF_SIDE - 1) as f32;
    let base = px.as_ptr();
    let dx_tail = [8.0f32 + LO - 1.0, 9.0f32 + LO - 1.0];
    let tail_sx0 = x + inverse[0] * dx_tail[0];
    let tail_sx1 = x + inverse[0] * dx_tail[1];
    let tail_sy0 = y + inverse[2] * dx_tail[0];
    let tail_sy1 = y + inverse[2] * dx_tail[1];

    // Because `(sx, sy)` is affine in `(dx, dy)`, all 100 samples are strictly
    // inside `[0, lim)` whenever the 4 corners of `[LO-1, LO+8]^2` clear the
    // boundary by a tiny floating-point rounding margin (`1e-4`). In that common
    // case skip the 20 inner-loop bounds reductions while preserving bit-exact
    // behavior on boundary cases via the checked path.
    let lo_d = LO - 1.0;
    let hi_d = (TSIDE - 1) as f32 + LO - 1.0;
    let all_strictly_inside = [lo_d, hi_d].into_iter().all(|dy| {
        [lo_d, hi_d].into_iter().all(|dx| {
            let cx = x + inverse[0] * dx + inverse[1] * dy;
            let cy = y + inverse[2] * dx + inverse[3] * dy;
            cx >= 1e-4 && cy >= 1e-4 && cx < lim - 1e-4 && cy < lim - 1e-4
        })
    });

    if all_strictly_inside {
        for j in 0..TSIDE {
            let dy = j as f32 + LO - 1.0;
            let b = inverse[1] * dy;
            let d = inverse[3] * dy;
            let (bs, ds) = (vdupq_n_f32(b), vdupq_n_f32(d));
            let row_off = j * TSIDE;
            for h in 0..2 {
                let sx = vaddq_f32(base_sx[h], bs);
                let sy = vaddq_f32(base_sy[h], ds);
                let (x0, y0) = (vcvtq_u32_f32(sx), vcvtq_u32_f32(sy));
                let fx = vsubq_f32(sx, vcvtq_f32_u32(x0));
                let fy = vsubq_f32(sy, vcvtq_f32_u32(y0));
                let mut at = [0u32; 4];
                // SAFETY: a four-element array.
                unsafe { vst1q_u32(at.as_mut_ptr(), vmlaq_n_u32(x0, y0, REF_SIDE as u32)) };
                let taps: [u32; 4] = core::array::from_fn(|l| {
                    let i = at[l] as usize;
                    // SAFETY: all 4 affine corners are strictly inside `[0, lim)`, so `x0, y0 <= REF_SIDE - 2`.
                    unsafe {
                        let above = base.add(i).cast::<u16>().read_unaligned();
                        let below = base.add(i + REF_SIDE).cast::<u16>().read_unaligned();
                        u32::from(u16::from_le(above)) | (u32::from(u16::from_le(below)) << 16)
                    }
                });
                // SAFETY: a four-element array.
                let taps = unsafe { vld1q_u32(taps.as_ptr()) };
                let pa = vcvtq_f32_u32(vandq_u32(taps, byte));
                let pb = vcvtq_f32_u32(vandq_u32(vshrq_n_u32::<8>(taps), byte));
                let pc = vcvtq_f32_u32(vandq_u32(vshrq_n_u32::<16>(taps), byte));
                let pd = vcvtq_f32_u32(vshrq_n_u32::<24>(taps));
                let top = vaddq_f32(pa, vmulq_f32(vsubq_f32(pb, pa), fx));
                let bottom = vaddq_f32(pc, vmulq_f32(vsubq_f32(pd, pc), fx));
                let v = vaddq_f32(vmulq_f32(top, vsubq_f32(one, fy)), vmulq_f32(bottom, fy));
                // SAFETY: `row_off + 4 * h + 4 <= TSIDE * TSIDE`.
                unsafe { vst1q_f32(out.as_mut_ptr().add(row_off + 4 * h), v) };
            }
            for (col, (tsx, tsy)) in [
                (8usize, (tail_sx0 + b, tail_sy0 + d)),
                (9, (tail_sx1 + b, tail_sy1 + d)),
            ] {
                let (tx0, ty0) = (tsx as usize, tsy as usize);
                let (tfx, tfy) = (tsx - tx0 as f32, tsy - ty0 as f32);
                let i = ty0 * REF_SIDE + tx0;
                // SAFETY: `tx0, ty0 <= REF_SIDE - 2` guaranteed by 4-corner check.
                let (a, b_px, c, d_px) = unsafe {
                    (
                        f32::from(*base.add(i)),
                        f32::from(*base.add(i + 1)),
                        f32::from(*base.add(i + REF_SIDE)),
                        f32::from(*base.add(i + REF_SIDE + 1)),
                    )
                };
                out[row_off + col] =
                    (a + (b_px - a) * tfx) * (1.0 - tfy) + (c + (d_px - c) * tfx) * tfy;
            }
        }
        return true;
    }

    for j in 0..TSIDE {
        let dy = j as f32 + LO - 1.0;
        let b = inverse[1] * dy;
        let d = inverse[3] * dy;
        let (bs, ds) = (vdupq_n_f32(b), vdupq_n_f32(d));
        let row_off = j * TSIDE;
        for h in 0..2 {
            let sx = vaddq_f32(base_sx[h], bs);
            let sy = vaddq_f32(base_sy[h], ds);
            let inside = vandq_u32(
                vandq_u32(vcgeq_f32(sx, zero), vcgeq_f32(sy, zero)),
                vandq_u32(vcltq_f32(sx, last), vcltq_f32(sy, last)),
            );
            if vminvq_u32(inside) == 0 {
                return false;
            }
            let (x0, y0) = (vcvtq_u32_f32(sx), vcvtq_u32_f32(sy));
            let fx = vsubq_f32(sx, vcvtq_f32_u32(x0));
            let fy = vsubq_f32(sy, vcvtq_f32_u32(y0));
            let mut at = [0u32; 4];
            // SAFETY: a four-element array.
            unsafe { vst1q_u32(at.as_mut_ptr(), vmlaq_n_u32(x0, y0, REF_SIDE as u32)) };
            let taps: [u32; 4] = core::array::from_fn(|l| {
                let i = at[l] as usize;
                // SAFETY: every lane passed the grid test, so `x0, y0 <= REF_SIDE - 2`.
                unsafe {
                    let above = base.add(i).cast::<u16>().read_unaligned();
                    let below = base.add(i + REF_SIDE).cast::<u16>().read_unaligned();
                    u32::from(u16::from_le(above)) | (u32::from(u16::from_le(below)) << 16)
                }
            });
            // SAFETY: a four-element array.
            let taps = unsafe { vld1q_u32(taps.as_ptr()) };
            let pa = vcvtq_f32_u32(vandq_u32(taps, byte));
            let pb = vcvtq_f32_u32(vandq_u32(vshrq_n_u32::<8>(taps), byte));
            let pc = vcvtq_f32_u32(vandq_u32(vshrq_n_u32::<16>(taps), byte));
            let pd = vcvtq_f32_u32(vshrq_n_u32::<24>(taps));
            let top = vaddq_f32(pa, vmulq_f32(vsubq_f32(pb, pa), fx));
            let bottom = vaddq_f32(pc, vmulq_f32(vsubq_f32(pd, pc), fx));
            let v = vaddq_f32(vmulq_f32(top, vsubq_f32(one, fy)), vmulq_f32(bottom, fy));
            // SAFETY: `row_off + 4 * h + 4 <= TSIDE * TSIDE`.
            unsafe { vst1q_f32(out.as_mut_ptr().add(row_off + 4 * h), v) };
        }
        for (col, (tsx, tsy)) in [
            (8usize, (tail_sx0 + b, tail_sy0 + d)),
            (9, (tail_sx1 + b, tail_sy1 + d)),
        ] {
            if !(tsx >= 0.0 && tsy >= 0.0 && tsx < lim && tsy < lim) {
                return false;
            }
            let (tx0, ty0) = (tsx as usize, tsy as usize);
            let (tfx, tfy) = (tsx - tx0 as f32, tsy - ty0 as f32);
            let i = ty0 * REF_SIDE + tx0;
            // SAFETY: `tx0, ty0 <= REF_SIDE - 2` checked above.
            let (a, b_px, c, d_px) = unsafe {
                (
                    f32::from(*base.add(i)),
                    f32::from(*base.add(i + 1)),
                    f32::from(*base.add(i + REF_SIDE)),
                    f32::from(*base.add(i + REF_SIDE + 1)),
                )
            };
            out[row_off + col] =
                (a + (b_px - a) * tfx) * (1.0 - tfy) + (c + (d_px - c) * tfx) * tfy;
        }
    }
    true
}

/// Template gradients, zero-mean values, Hessian sums, and norm (see
/// `from_samples_scalar`), one row of eight samples in two registers.
pub(super) fn from_samples(
    t: &[f32; TSIDE * TSIDE],
    value: &mut [f32; SIDE * SIDE],
    gx: &mut [f32; SIDE * SIDE],
    gy: &mut [f32; SIDE * SIDE],
) -> (f32, f32, f32, f32) {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { from_samples_neon(t, value, gx, gy) }
}

#[target_feature(enable = "neon")]
fn from_samples_neon(
    t: &[f32; TSIDE * TSIDE],
    value: &mut [f32; SIDE * SIDE],
    gx: &mut [f32; SIDE * SIDE],
    gy: &mut [f32; SIDE * SIDE],
) -> (f32, f32, f32, f32) {
    let half = vdupq_n_f32(0.5);
    let z = vdupq_n_f32(0.0);
    let mut sum = [z, z];
    let mut hxx = [z, z];
    let mut hxy = [z, z];
    let mut hyy = [z, z];
    let mut rows = [[z, z]; SIDE];
    let tp = t.as_ptr();
    let gxp = gx.as_mut_ptr();
    let gyp = gy.as_mut_ptr();
    // SAFETY: for `j in 0..8`, `h in 0..2`, `k = (j + 1) * 10 + 1 + 4 * h`
    // satisfies `k - 10 >= 1` and `k + 10 + 4 <= 100 = TSIDE * TSIDE`.
    unsafe {
        for (j, row_slot) in rows.iter_mut().enumerate() {
            for h in 0..2 {
                let k = (j + 1) * TSIDE + 1 + 4 * h;
                let o = j * SIDE + 4 * h;
                let center = vld1q_f32(tp.add(k));
                let left = vld1q_f32(tp.add(k - 1));
                let right = vld1q_f32(tp.add(k + 1));
                let above = vld1q_f32(tp.add(k - TSIDE));
                let below = vld1q_f32(tp.add(k + TSIDE));
                let x = vmulq_f32(half, vsubq_f32(right, left));
                let y = vmulq_f32(half, vsubq_f32(below, above));
                row_slot[h] = center;
                sum[h] = vaddq_f32(sum[h], center);
                vst1q_f32(gxp.add(o), x);
                vst1q_f32(gyp.add(o), y);
                hxx[h] = vaddq_f32(hxx[h], vmulq_f32(x, x));
                hxy[h] = vaddq_f32(hxy[h], vmulq_f32(x, y));
                hyy[h] = vaddq_f32(hyy[h], vmulq_f32(y, y));
            }
        }
        let vmean = vdupq_n_f32(sum8(sum) / (SIDE * SIDE) as f32);
        let mut norm = [z, z];
        let vp = value.as_mut_ptr();
        for (j, row) in rows.iter().enumerate() {
            for h in 0..2 {
                let v = vsubq_f32(row[h], vmean);
                vst1q_f32(vp.add(j * SIDE + 4 * h), v);
                norm[h] = vaddq_f32(norm[h], vmulq_f32(v, v));
            }
        }
        (sum8(hxx), sum8(hxy), sum8(hyy), sum8(norm))
    }
}

/// Eight bytes from `p` as two `f32` registers.
///
/// # Safety
/// `p` points at 8 readable bytes.
#[inline]
#[target_feature(enable = "neon")]
unsafe fn eight(p: *const u8) -> [float32x4_t; 2] {
    // SAFETY: the caller's 8 bytes.
    let wide = vmovl_u8(unsafe { vld1_u8(p) });
    [
        vcvtq_f32_s32(vreinterpretq_s32_u32(vmovl_u16(vget_low_u16(wide)))),
        vcvtq_f32_s32(vreinterpretq_s32_u32(vmovl_u16(vget_high_u16(wide)))),
    ]
}

/// Loads all 8 bilinear window rows into 16 NEON registers (reusing each bottom
/// row as the next top row: 18 `eight()` calls instead of 32).
///
/// # Safety
/// `top + SIDE * stride + SIDE < data.len()`.
#[inline]
#[target_feature(enable = "neon")]
unsafe fn load_window_rows_neon(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
) -> ([[float32x4_t; 2]; SIDE], [float32x4_t; 2]) {
    let [w00, w01, w10, w11] = w.map(|v| vdupq_n_f32(v));
    let z = vdupq_n_f32(0.0);
    let mut sum = [z, z];
    let mut rows = [[z, z]; SIDE];
    // SAFETY: caller asserted `top + SIDE * stride + SIDE < data.len()`.
    unsafe {
        let mut p = data.as_ptr().add(top);
        let mut a = eight(p);
        let p8 = vdupq_n_f32(f32::from(*p.add(8)));
        let mut b = [vextq_f32::<1>(a[0], a[1]), vextq_f32::<1>(a[1], p8)];
        for row_slot in &mut rows {
            p = p.add(stride);
            let c = eight(p);
            let c8 = vdupq_n_f32(f32::from(*p.add(8)));
            let d = [vextq_f32::<1>(c[0], c[1]), vextq_f32::<1>(c[1], c8)];
            for h in 0..2 {
                let v = vaddq_f32(
                    vaddq_f32(
                        vaddq_f32(vmulq_f32(w00, a[h]), vmulq_f32(w01, b[h])),
                        vmulq_f32(w10, c[h]),
                    ),
                    vmulq_f32(w11, d[h]),
                );
                row_slot[h] = v;
                sum[h] = vaddq_f32(sum[h], v);
            }
            a = c;
            b = d;
        }
    }
    (rows, sum)
}

/// The window's bilinear rows and column sums (see `window_rows_scalar`),
/// a row of eight samples in two registers.
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn window_rows(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    out: &mut [f32; SIDE * SIDE],
    sums: &mut [f32; SIDE],
) {
    assert!(top + SIDE * stride + SIDE < data.len());
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { window_rows_neon(data, top, stride, w, out, sums) }
}

#[cfg_attr(not(test), allow(dead_code))]
#[target_feature(enable = "neon")]
fn window_rows_neon(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    out: &mut [f32; SIDE * SIDE],
    sums: &mut [f32; SIDE],
) {
    // SAFETY: bounds asserted above; `out` holds 64 floats, `sums` 8.
    unsafe {
        let (rows, sum_add) = load_window_rows_neon(data, top, stride, w);
        let sum = [
            vaddq_f32(vld1q_f32(sums.as_ptr()), sum_add[0]),
            vaddq_f32(vld1q_f32(sums.as_ptr().add(4)), sum_add[1]),
        ];
        for (j, row) in rows.iter().enumerate() {
            vst1q_f32(out.as_mut_ptr().add(j * SIDE), row[0]);
            vst1q_f32(out.as_mut_ptr().add(j * SIDE + 4), row[1]);
        }
        vst1q_f32(sums.as_mut_ptr(), sum[0]);
        vst1q_f32(sums.as_mut_ptr().add(4), sum[1]);
    }
}

/// An alignment step's lane sums (see `step_sums_scalar`): `bx += gx e`,
/// `by += gy e` with `e = w - value`, a window row in two registers.
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn step_sums(
    w: &[f32; SIDE * SIDE],
    value: &[f32; SIDE * SIDE],
    gx: &[f32; SIDE * SIDE],
    gy: &[f32; SIDE * SIDE],
    bx: &mut [f32; SIDE],
    by: &mut [f32; SIDE],
) {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { step_sums_neon(w, value, gx, gy, bx, by) }
}

#[cfg_attr(not(test), allow(dead_code))]
#[target_feature(enable = "neon")]
fn step_sums_neon(
    w: &[f32; SIDE * SIDE],
    value: &[f32; SIDE * SIDE],
    gx: &[f32; SIDE * SIDE],
    gy: &[f32; SIDE * SIDE],
    bx: &mut [f32; SIDE],
    by: &mut [f32; SIDE],
) {
    // SAFETY: every load and store is four values inside a 64- or 8-value
    // array.
    unsafe {
        let mut x = [vld1q_f32(bx.as_ptr()), vld1q_f32(bx.as_ptr().add(4))];
        let mut y = [vld1q_f32(by.as_ptr()), vld1q_f32(by.as_ptr().add(4))];
        for k in (0..SIDE * SIDE).step_by(4) {
            let e = vsubq_f32(
                vld1q_f32(w.as_ptr().add(k)),
                vld1q_f32(value.as_ptr().add(k)),
            );
            let h = (k / 4) % 2;
            x[h] = vaddq_f32(x[h], vmulq_f32(vld1q_f32(gx.as_ptr().add(k)), e));
            y[h] = vaddq_f32(y[h], vmulq_f32(vld1q_f32(gy.as_ptr().add(k)), e));
        }
        vst1q_f32(bx.as_mut_ptr(), x[0]);
        vst1q_f32(bx.as_mut_ptr().add(4), x[1]);
        vst1q_f32(by.as_mut_ptr(), y[0]);
        vst1q_f32(by.as_mut_ptr().add(4), y[1]);
    }
}

/// Fused window sample, zero-mean subtraction, and alignment step sums
/// `(bx, by)`, keeping all 8 window rows in NEON registers.
pub(super) fn align_step(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    value: &[f32; SIDE * SIDE],
    gx: &[f32; SIDE * SIDE],
    gy: &[f32; SIDE * SIDE],
) -> (f32, f32) {
    assert!(top + SIDE * stride + SIDE < data.len());
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { align_step_neon(data, top, stride, w, value, gx, gy) }
}

#[target_feature(enable = "neon")]
fn align_step_neon(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    value: &[f32; SIDE * SIDE],
    gx: &[f32; SIDE * SIDE],
    gy: &[f32; SIDE * SIDE],
) -> (f32, f32) {
    // SAFETY: bounds asserted above; `value`, `gx`, `gy` hold 64 floats.
    unsafe {
        let (rows, sum) = load_window_rows_neon(data, top, stride, w);
        let vmean = vdupq_n_f32(sum8(sum) / (SIDE * SIDE) as f32);
        let z = vdupq_n_f32(0.0);
        let mut bx = [z, z];
        let mut by = [z, z];
        for (j, row) in rows.iter().enumerate() {
            for h in 0..2 {
                let k = j * SIDE + 4 * h;
                let e = vsubq_f32(vsubq_f32(row[h], vmean), vld1q_f32(value.as_ptr().add(k)));
                bx[h] = vaddq_f32(bx[h], vmulq_f32(vld1q_f32(gx.as_ptr().add(k)), e));
                by[h] = vaddq_f32(by[h], vmulq_f32(vld1q_f32(gy.as_ptr().add(k)), e));
            }
        }
        (sum8(bx), sum8(by))
    }
}

/// Fused zero-mean window sample and correlation sums `(num, nw)` in NEON
/// registers (bit-identical to `window_zncc_scalar`).
pub(super) fn window_zncc(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    value: &[f32; SIDE * SIDE],
) -> (f32, f32) {
    assert!(top + SIDE * stride + SIDE < data.len());
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { window_zncc_neon(data, top, stride, w, value) }
}

#[target_feature(enable = "neon")]
fn window_zncc_neon(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    value: &[f32; SIDE * SIDE],
) -> (f32, f32) {
    // SAFETY: bounds asserted above; `value` holds 64 floats.
    unsafe {
        let (rows, sum) = load_window_rows_neon(data, top, stride, w);
        let vmean = vdupq_n_f32(sum8(sum) / (SIDE * SIDE) as f32);
        let z = vdupq_n_f32(0.0);
        let mut num = [z, z];
        let mut nw = [z, z];
        for (j, row) in rows.iter().enumerate() {
            for h in 0..2 {
                let k = j * SIDE + 4 * h;
                let v = vsubq_f32(row[h], vmean);
                num[h] = vaddq_f32(num[h], vmulq_f32(v, vld1q_f32(value.as_ptr().add(k))));
                nw[h] = vaddq_f32(nw[h], vmulq_f32(v, v));
            }
        }
        (sum8(num), sum8(nw))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        RefLevel, from_samples_scalar, sample_rows, sample_rows_neon, sample_rows_scalar,
        step_sums_scalar, window_rows_scalar, window_zncc_scalar,
    };
    use super::*;

    /// A small deterministic generator for the test inputs.
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) as u32
        }

        fn range(&mut self, lo: f32, hi: f32) -> f32 {
            lo + (hi - lo) * (self.next() % 1_000_000) as f32 / 1_000_000.0
        }

        fn pixel(&mut self) -> u8 {
            match self.next() % 8 {
                0 => 0,
                1 => 255,
                _ => (self.next() % 256) as u8,
            }
        }
    }

    fn bits<const N: usize>(v: &[f32; N]) -> [u32; N] {
        v.map(f32::to_bits)
    }

    #[test]
    fn template_samples_match_scalar_exactly() {
        crate::accel::conform_neon(&["eidos.mapping.guided_template_build"], || {
            let mut rng = Lcg(3);
            let mut inside = 0;
            for case in 0..2000 {
                let mut px = [0u8; REF_SIDE * REF_SIDE];
                px.iter_mut().for_each(|p| *p = rng.pixel());
                let level = RefLevel {
                    px,
                    x: rng.range(8.0, 11.0),
                    y: rng.range(8.0, 11.0),
                };
                // Warps near a similarity, and some far enough to leave the grid.
                let spread = if case % 4 == 0 { 2.5 } else { 0.4 };
                let inverse = [
                    1.0 + rng.range(-spread, spread),
                    rng.range(-spread, spread),
                    rng.range(-spread, spread),
                    1.0 + rng.range(-spread, spread),
                ];
                let (mut want, mut got) = ([1.0f32; TSIDE * TSIDE], [2.0f32; TSIDE * TSIDE]);
                let w = sample_rows_scalar(&level, inverse, &mut want);
                let g = sample_rows_neon(&level, inverse, &mut got);
                assert_eq!(sample_rows(&level, inverse, &mut [0.0; TSIDE * TSIDE]), w);
                assert_eq!(g, w, "case {case}");
                if w.is_some() {
                    inside += 1;
                    assert_eq!(bits(&got), bits(&want), "case {case}");

                    let (mut wv, mut wgx, mut wgy) = (
                        [0.0f32; SIDE * SIDE],
                        [0.0f32; SIDE * SIDE],
                        [0.0f32; SIDE * SIDE],
                    );
                    let (mut gv, mut ggx, mut ggy) = (
                        [0.0f32; SIDE * SIDE],
                        [0.0f32; SIDE * SIDE],
                        [0.0f32; SIDE * SIDE],
                    );
                    let ws = from_samples_scalar(&want, &mut wv, &mut wgx, &mut wgy);
                    let gs = from_samples(&got, &mut gv, &mut ggx, &mut ggy);
                    assert_eq!(bits(&gv), bits(&wv), "from_samples value case {case}");
                    assert_eq!(bits(&ggx), bits(&wgx), "from_samples gx case {case}");
                    assert_eq!(bits(&ggy), bits(&wgy), "from_samples gy case {case}");
                    assert_eq!(
                        [
                            gs.0.to_bits(),
                            gs.1.to_bits(),
                            gs.2.to_bits(),
                            gs.3.to_bits()
                        ],
                        [
                            ws.0.to_bits(),
                            ws.1.to_bits(),
                            ws.2.to_bits(),
                            ws.3.to_bits()
                        ],
                        "from_samples sums case {case}"
                    );
                }
            }
            assert!(inside > 1000, "{inside} templates inside the grid");
        });
    }

    #[test]
    fn window_and_step_sums_match_scalar_exactly() {
        crate::accel::conform_neon(&["eidos.mapping.guided_template_align"], || {
            let mut rng = Lcg(4);
            for case in 0..2000 {
                let stride = SIDE + 1 + (rng.next() % 9) as usize;
                let rows = SIDE + 1 + (rng.next() % 3) as usize;
                let data: Vec<u8> = (0..rows * stride).map(|_| rng.pixel()).collect();
                let top = (rng.next() as usize) % (stride - SIDE);
                let (fx, fy) = (rng.range(0.0, 1.0), rng.range(0.0, 1.0));
                let w = [
                    (1.0 - fx) * (1.0 - fy),
                    fx * (1.0 - fy),
                    (1.0 - fx) * fy,
                    fx * fy,
                ];
                let (mut want, mut got) = ([0.0f32; SIDE * SIDE], [0.0f32; SIDE * SIDE]);
                let (mut want_sums, mut got_sums) = ([0.0f32; SIDE], [0.0f32; SIDE]);
                window_rows_scalar(&data, top, stride, w, &mut want, &mut want_sums);
                window_rows(&data, top, stride, w, &mut got, &mut got_sums);
                assert_eq!(bits(&got), bits(&want), "window case {case}");
                assert_eq!(bits(&got_sums), bits(&want_sums), "sums case {case}");

                let noise = |rng: &mut Lcg| -> [f32; SIDE * SIDE] {
                    core::array::from_fn(|_| rng.range(-300.0, 300.0))
                };
                let (value, gx, gy) = (noise(&mut rng), noise(&mut rng), noise(&mut rng));
                let start: [f32; SIDE] = core::array::from_fn(|_| rng.range(-1.0, 1.0));
                let (mut want_x, mut want_y, mut got_x, mut got_y) = (start, start, start, start);
                step_sums_scalar(&want, &value, &gx, &gy, &mut want_x, &mut want_y);
                step_sums(&want, &value, &gx, &gy, &mut got_x, &mut got_y);
                assert_eq!(bits(&got_x), bits(&want_x), "bx case {case}");
                assert_eq!(bits(&got_y), bits(&want_y), "by case {case}");

                let mean = want_sums.iter().sum::<f32>() / (SIDE * SIDE) as f32;
                let mut zero_mean = want;
                for v in &mut zero_mean {
                    *v -= mean;
                }
                let (mut sx, mut sy) = ([0.0f32; SIDE], [0.0f32; SIDE]);
                step_sums_scalar(&zero_mean, &value, &gx, &gy, &mut sx, &mut sy);
                let (gbx, gby) = align_step(&data, top, stride, w, &value, &gx, &gy);
                assert_eq!(
                    gbx.to_bits(),
                    sx.iter().sum::<f32>().to_bits(),
                    "align_step bx case {case}"
                );
                assert_eq!(
                    gby.to_bits(),
                    sy.iter().sum::<f32>().to_bits(),
                    "align_step by case {case}"
                );

                let (wnum, wnw) = window_zncc_scalar(&data, top, stride, w, &value);
                let (gnum, gnw) = window_zncc(&data, top, stride, w, &value);
                assert_eq!(gnum.to_bits(), wnum.to_bits(), "zncc num case {case}");
                assert_eq!(gnw.to_bits(), wnw.to_bits(), "zncc nw case {case}");
            }
        });
    }
}
