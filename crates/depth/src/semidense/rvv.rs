#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The zero-mean NCC of the semi-dense search on riscv64 in RVV 1.0 (inline
//! assembly in `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`). Written, untested on board.
//!
//! The means and the three moments are ordered reductions (`vfredosum`), so
//! each is the scalar running sum in pattern order at every vector length.
//! The epipolar projection and the bilinear sampling stay scalar.

use core::arch::asm;

use super::zncc as scalar_zncc;

/// [`super::zncc`] with V present.
pub(super) fn zncc(a: &[f32], b: &[f32]) -> Option<f32> {
    let len = a.len().min(b.len());
    if len == 0 {
        return scalar_zncc(a, b);
    }
    let n = len as f32;
    // The start value of `Sum` for `f32`, whichever zero it is.
    let start = core::iter::empty::<f32>().sum::<f32>();
    let mut moments = [0.0f32; 3];
    // SAFETY: `len` values are readable through both pointers, V is present.
    let (sum_a, sum_b) = unsafe {
        (
            sum_loop(a.as_ptr(), len, start),
            sum_loop(b.as_ptr(), len, start),
        )
    };
    let (mean_a, mean_b) = (sum_a / n, sum_b / n);
    // SAFETY: as above; `moments` holds the three results.
    unsafe {
        moments_loop(
            a.as_ptr(),
            b.as_ptr(),
            len,
            mean_a,
            mean_b,
            moments.as_mut_ptr(),
        )
    };
    let [sab, saa, sbb] = moments;
    let den = (saa * sbb).sqrt();
    (den > 1e-6).then(|| sab / den)
}

#[inline(never)]
unsafe fn sum_loop(p: *const f32, n: usize, start: f32) -> f32 {
    let sum: f32;
    asm!(
        ".option push",
        ".option arch, +v",
        "vsetvli zero, {one}, e32, m1, ta, ma",
        "vfmv.s.f v4, {start}",
        "2:",
        "vsetvli {vl}, {n}, e32, m4, ta, ma",
        "vle32.v v8, ({p})",
        "vfredosum.vs v4, v8, v4",
        "slli {t}, {vl}, 2",
        "add {p}, {p}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        "vsetvli zero, {one}, e32, m1, ta, ma",
        "vfmv.f.s {sum}, v4",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        p = inout(reg) p => _,
        one = in(reg) 1usize,
        start = in(freg) start,
        sum = lateout(freg) sum,
        options(nostack, readonly),
    );
    sum
}

#[inline(never)]
unsafe fn moments_loop(
    a: *const f32,
    b: *const f32,
    n: usize,
    mean_a: f32,
    mean_b: f32,
    out: *mut f32,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "vsetvli zero, {one}, e32, m1, ta, ma",
        "vfmv.s.f v1, {zero}",
        "vfmv.s.f v2, {zero}",
        "vfmv.s.f v3, {zero}",
        "2:",
        "vsetvli {vl}, {n}, e32, m2, ta, ma",
        "vle32.v v8, ({a})",
        "vle32.v v10, ({b})",
        "vfsub.vf v8, v8, {ma}",
        "vfsub.vf v10, v10, {mb}",
        "vfmul.vv v12, v8, v10",
        "vfredosum.vs v1, v12, v1",
        "vfmul.vv v12, v8, v8",
        "vfredosum.vs v2, v12, v2",
        "vfmul.vv v12, v10, v10",
        "vfredosum.vs v3, v12, v3",
        "slli {t}, {vl}, 2",
        "add {a}, {a}, {t}",
        "add {b}, {b}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        "vsetvli zero, {one}, e32, m1, ta, ma",
        "vse32.v v1, ({out})",
        "addi {t}, {out}, 4",
        "vse32.v v2, ({t})",
        "addi {t}, {out}, 8",
        "vse32.v v3, ({t})",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        a = inout(reg) a => _,
        b = inout(reg) b => _,
        one = in(reg) 1usize,
        ma = in(freg) mean_a,
        mb = in(freg) mean_b,
        zero = in(freg) 0.0f32,
        out = in(reg) out,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rvv_zncc_matches_scalar() {
        crate::accel::conform(
            "eidos.depth.semidense_depth",
            daedalus_accel::Backend::Rvv,
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                let mut seed = 0x2545_f491_4f6c_dd1du64;
                let mut next = move || {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    (seed >> 56) as f32 + (seed & 0xffff) as f32 / 65536.0
                };
                let mut some = 0;
                for n in 0..70 {
                    for round in 0..200 {
                        let mut a = std::vec![0.0f32; n];
                        let mut b = std::vec![0.0f32; n];
                        for i in 0..n {
                            a[i] = match round % 5 {
                                0 => 37.0,
                                _ => next(),
                            };
                            b[i] = match round % 7 {
                                1 => a[i] * 0.5 + 3.0,
                                2 => 0.0,
                                _ => next(),
                            };
                        }
                        let want = scalar_zncc(&a, &b);
                        let got = zncc(&a, &b);
                        some += usize::from(want.is_some());
                        assert_eq!(got.map(f32::to_bits), want.map(f32::to_bits), "{n} {round}");
                    }
                }
                assert!(some > 0);
            },
        );
    }
}
