#![allow(unsafe_code)]
//! NEON sum of absolute differences along one block row.

use core::arch::aarch64::*;

/// `a.iter().zip(b).map(|(a, b)| a.abs_diff(*b) as u32).sum()`.
#[inline]
pub(super) fn span_sad(a: &[u8], b: &[u8]) -> u32 {
    let n = a.len().min(b.len());
    // SAFETY: NEON is baseline on aarch64; every load is below `n`.
    unsafe { span_sad_neon(&a[..n], &b[..n]) }
}

#[target_feature(enable = "neon")]
fn span_sad_neon(a: &[u8], b: &[u8]) -> u32 {
    let n = a.len();
    let mut sums = vdupq_n_u32(0);
    let mut i = 0;
    while i + 16 <= n {
        // SAFETY: `i + 16 <= n` and both slices hold `n` bytes.
        let (x, y) = unsafe { (vld1q_u8(a.as_ptr().add(i)), vld1q_u8(b.as_ptr().add(i))) };
        sums = vpadalq_u16(sums, vpaddlq_u8(vabdq_u8(x, y)));
        i += 16;
    }
    let mut sum = vaddvq_u32(sums);
    if i + 8 <= n {
        // SAFETY: `i + 8 <= n` and both slices hold `n` bytes.
        let (x, y) = unsafe { (vld1_u8(a.as_ptr().add(i)), vld1_u8(b.as_ptr().add(i))) };
        sum += vaddlv_u16(vpaddl_u8(vabd_u8(x, y)));
        i += 8;
    }
    for (&x, &y) in a[i..].iter().zip(&b[i..]) {
        sum += u32::from(x.abs_diff(y));
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    #[test]
    fn span_sad_matches_the_byte_sum_at_every_tail() {
        crate::accel::conform(
            "eidos.motion.dense_block_matching",
            daedalus_accel::Backend::Neon64,
            || {
                let mut state = 0x9e37_79b9u32;
                let mut byte = || {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    match (state >> 28) % 4 {
                        0 => 0,
                        1 => 255,
                        _ => (state >> 16) as u8,
                    }
                };
                for n in (0..=72).chain([95, 127, 129, 257, 2049]) {
                    for _ in 0..16 {
                        let a: Vec<u8> = (0..n).map(|_| byte()).collect();
                        let b: Vec<u8> = (0..n).map(|_| byte()).collect();
                        let want: u32 = a
                            .iter()
                            .zip(&b)
                            .map(|(&x, &y)| u32::from(x.abs_diff(y)))
                            .sum();
                        assert_eq!(span_sad(&a, &b), want, "length {n}");
                    }
                }
            },
        );
    }
}
