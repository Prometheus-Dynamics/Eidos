#![allow(unsafe_code)]
//! NEON forms of the guided template's loops (`guided.rs`): the warped
//! template rows, the alignment window's bilinear rows with their column
//! sums, and each step's `gx e`, `gy e` lane sums. Every lane takes the
//! scalar code's `f32` operations in their order (no fused multiply-add), so
//! the results are the scalar ones bit for bit.

use core::arch::aarch64::{
    float32x4_t, vaddq_f32, vandq_u32, vcgeq_f32, vcltq_f32, vcvtq_f32_s32, vcvtq_f32_u32,
    vcvtq_u32_f32, vdupq_n_f32, vdupq_n_u32, vget_high_u16, vget_low_u16, vld1_u8, vld1q_f32,
    vld1q_u32, vminvq_u32, vmlaq_n_u32, vmovl_u8, vmovl_u16, vmulq_f32, vreinterpretq_s32_u32,
    vshrq_n_u32, vst1q_f32, vst1q_u32, vsubq_f32,
};

use super::{REF_SIDE, SIDE, TSIDE};

/// One template row (see `sample_rows_scalar`): the samples at
/// `(x + a dx + b, y + c dx + d)` for the row's `dx`, four at a step (the
/// last step overlaps the one before); false where one leaves the grid.
#[allow(clippy::too_many_arguments)]
pub(super) fn template_row(
    px: &[u8; REF_SIDE * REF_SIDE],
    dx: &[f32; TSIDE],
    (x, a, b): (f32, f32, f32),
    (y, c, d): (f32, f32, f32),
    out: &mut [f32; TSIDE],
) -> bool {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { template_row_neon(px, dx, (x, a, b), (y, c, d), out) }
}

#[target_feature(enable = "neon")]
fn template_row_neon(
    px: &[u8; REF_SIDE * REF_SIDE],
    dx: &[f32; TSIDE],
    (x, a, b): (f32, f32, f32),
    (y, c, d): (f32, f32, f32),
    out: &mut [f32; TSIDE],
) -> bool {
    let (xs, as_, bs) = (vdupq_n_f32(x), vdupq_n_f32(a), vdupq_n_f32(b));
    let (ys, cs, ds) = (vdupq_n_f32(y), vdupq_n_f32(c), vdupq_n_f32(d));
    let (zero, one, last) = (
        vdupq_n_f32(0.0),
        vdupq_n_f32(1.0),
        vdupq_n_f32((REF_SIDE - 1) as f32),
    );
    for start in [0, 4, TSIDE - 4] {
        // SAFETY: `start + 4 <= TSIDE`.
        let dxv = unsafe { vld1q_f32(dx.as_ptr().add(start)) };
        let sx = vaddq_f32(vaddq_f32(xs, vmulq_f32(as_, dxv)), bs);
        let sy = vaddq_f32(vaddq_f32(ys, vmulq_f32(cs, dxv)), ds);
        // `RefLevel::at`'s test; NaN fails every comparison.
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
        // Each lane's taps: the pair above in the low 16 bits, below in
        // the high 16, as two unaligned 16-bit loads from the grid.
        let mut at = [0u32; 4];
        // SAFETY: a four-element array.
        unsafe { vst1q_u32(at.as_mut_ptr(), vmlaq_n_u32(x0, y0, REF_SIDE as u32)) };
        let base = px.as_ptr();
        let taps: [u32; 4] = core::array::from_fn(|l| {
            let i = at[l] as usize;
            // SAFETY: every lane passed the grid test, so `x0 <= REF_SIDE - 2`
            // and `y0 <= REF_SIDE - 2`: bytes `i..=i + REF_SIDE + 1` are in
            // `px`.
            unsafe {
                let above = base.add(i).cast::<u16>().read_unaligned();
                let below = base.add(i + REF_SIDE).cast::<u16>().read_unaligned();
                u32::from(u16::from_le(above)) | u32::from(u16::from_le(below)) << 16
            }
        });
        // SAFETY: a four-element array.
        let taps = unsafe { vld1q_u32(taps.as_ptr()) };
        let byte = vdupq_n_u32(0xff);
        let tap = |shift: u32| match shift {
            0 => vcvtq_f32_u32(vandq_u32(taps, byte)),
            8 => vcvtq_f32_u32(vandq_u32(vshrq_n_u32::<8>(taps), byte)),
            16 => vcvtq_f32_u32(vandq_u32(vshrq_n_u32::<16>(taps), byte)),
            _ => vcvtq_f32_u32(vshrq_n_u32::<24>(taps)),
        };
        let (pa, pb, pc, pd) = (tap(0), tap(8), tap(16), tap(24));
        let top = vaddq_f32(pa, vmulq_f32(vsubq_f32(pb, pa), fx));
        let bottom = vaddq_f32(pc, vmulq_f32(vsubq_f32(pd, pc), fx));
        let v = vaddq_f32(vmulq_f32(top, vsubq_f32(one, fy)), vmulq_f32(bottom, fy));
        // SAFETY: `start + 4 <= TSIDE`.
        unsafe { vst1q_f32(out.as_mut_ptr().add(start), v) };
    }
    true
}

/// Eight bytes from `p` as two `f32` registers.
///
/// # Safety
/// `p` points at 8 readable bytes.
#[target_feature(enable = "neon")]
unsafe fn eight(p: *const u8) -> [float32x4_t; 2] {
    // SAFETY: the caller's 8 bytes.
    let wide = vmovl_u8(unsafe { vld1_u8(p) });
    [
        vcvtq_f32_s32(vreinterpretq_s32_u32(vmovl_u16(vget_low_u16(wide)))),
        vcvtq_f32_s32(vreinterpretq_s32_u32(vmovl_u16(vget_high_u16(wide)))),
    ]
}

/// The window's bilinear rows and column sums (see `window_rows_scalar`),
/// a row of eight samples in two registers.
pub(super) fn window_rows(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    out: &mut [f32; SIDE * SIDE],
    sums: &mut [f32; SIDE],
) {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { window_rows_neon(data, top, stride, w, out, sums) }
}

#[target_feature(enable = "neon")]
fn window_rows_neon(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    out: &mut [f32; SIDE * SIDE],
    sums: &mut [f32; SIDE],
) {
    let [w00, w01, w10, w11] = w.map(|v| vdupq_n_f32(v));
    // SAFETY: eight-element arrays.
    let mut sum = unsafe { [vld1q_f32(sums.as_ptr()), vld1q_f32(sums.as_ptr().add(4))] };
    for j in 0..SIDE {
        let r0 = &data[top + j * stride..][..SIDE + 1];
        let r1 = &data[top + (j + 1) * stride..][..SIDE + 1];
        // SAFETY: each row slice holds `SIDE + 1` bytes: 8 from 0 and 1.
        let (a, b, c, d) = unsafe {
            (
                eight(r0.as_ptr()),
                eight(r0.as_ptr().add(1)),
                eight(r1.as_ptr()),
                eight(r1.as_ptr().add(1)),
            )
        };
        for h in 0..2 {
            let v = vaddq_f32(
                vaddq_f32(
                    vaddq_f32(vmulq_f32(w00, a[h]), vmulq_f32(w01, b[h])),
                    vmulq_f32(w10, c[h]),
                ),
                vmulq_f32(w11, d[h]),
            );
            // SAFETY: row `j`, half `h`: four of the 64 samples.
            unsafe { vst1q_f32(out.as_mut_ptr().add(j * SIDE + 4 * h), v) };
            sum[h] = vaddq_f32(sum[h], v);
        }
    }
    // SAFETY: eight-element array.
    unsafe {
        vst1q_f32(sums.as_mut_ptr(), sum[0]);
        vst1q_f32(sums.as_mut_ptr().add(4), sum[1]);
    }
}

/// An alignment step's lane sums (see `step_sums_scalar`): `bx += gx e`,
/// `by += gy e` with `e = w - value`, a window row in two registers.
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

#[cfg(test)]
mod tests {
    use super::super::{
        RefLevel, sample_rows, sample_rows_neon, sample_rows_scalar, step_sums_scalar,
        window_rows_scalar,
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
            }
        });
    }
}
