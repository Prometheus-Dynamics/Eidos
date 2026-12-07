//! AArch64 NEON widening INT8 dot-product kernel for `eidos-ml`.

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code)]
#[inline]
pub(crate) fn dot_i8_offset_neon(a: &[i8], b: &[i8], a_zp: i32, b_zp: i32) -> i32 {
    use core::arch::aarch64::{
        vaddlvq_s16, vaddvq_s32, vdupq_n_s32, vget_high_s8, vget_low_s8, vld1q_s8, vmovl_s8,
        vmull_s8, vpadalq_s16,
    };
    let n = a.len();
    let chunks = n / 16;
    // sum (a - az)(b - bz) = sum(a*b) - az*sum(b) - bz*sum(a) + n*az*bz
    // SAFETY: pointer offsets stay strictly within `chunks * 16 <= n = a.len() = b.len()`,
    // and NEON is part of the mandatory aarch64 baseline ISA.
    let (sum_ab, sum_a, sum_b) = unsafe {
        let mut acc_ab = vdupq_n_s32(0);
        let mut s_a = 0i32;
        let mut s_b = 0i32;
        let pa = a.as_ptr();
        let pb = b.as_ptr();
        for c in 0..chunks {
            let va = vld1q_s8(pa.add(c * 16));
            let vb = vld1q_s8(pb.add(c * 16));
            let p_lo = vmull_s8(vget_low_s8(va), vget_low_s8(vb));
            let p_hi = vmull_s8(vget_high_s8(va), vget_high_s8(vb));
            acc_ab = vpadalq_s16(acc_ab, p_lo);
            acc_ab = vpadalq_s16(acc_ab, p_hi);
            if b_zp != 0 {
                s_a += vaddlvq_s16(vmovl_s8(vget_low_s8(va)))
                    + vaddlvq_s16(vmovl_s8(vget_high_s8(va)));
            }
            if a_zp != 0 {
                s_b += vaddlvq_s16(vmovl_s8(vget_low_s8(vb)))
                    + vaddlvq_s16(vmovl_s8(vget_high_s8(vb)));
            }
        }
        (vaddvq_s32(acc_ab), s_a, s_b)
    };
    let tail_start = chunks * 16;
    let mut total = sum_ab - a_zp * sum_b - b_zp * sum_a + (tail_start as i32) * a_zp * b_zp;
    if tail_start < n {
        total += crate::ops::dot_i8_offset_scalar(&a[tail_start..], &b[tail_start..], a_zp, b_zp);
    }
    total
}
