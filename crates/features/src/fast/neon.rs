#![allow(unsafe_code)]
//! The FAST row test on NEON (16 lanes).

use alloc::vec::Vec;

use core::arch::aarch64::{
    uint8x16_t, vaddq_u8, vandq_u8, vcgtq_u8, vdupq_n_u8, vld1q_u8, vmaxq_u8, vmaxvq_u8, vorrq_u8,
    vqaddq_u8, vqsubq_u8, vst1q_u8,
};

use super::{FastType, PREFILTER_PAIRS};

/// See `simd::row_candidates`.
pub(crate) fn row_candidates(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe {
        match kind {
            FastType::Type9_16 => row_candidates_neon::<16>(rows, width, threshold, kind, out),
            FastType::Type7_12 => row_candidates_neon::<12>(rows, width, threshold, kind, out),
            FastType::Type5_8 => row_candidates_neon::<8>(rows, width, threshold, kind, out),
        }
    }
}

/// `P` is `kind`'s circle size, a constant so the mask loops unroll.
#[target_feature(enable = "neon")]
unsafe fn row_candidates_neon<const P: usize>(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
) -> usize {
    let pattern = P;
    let steps = pattern + pattern / 2 + 1;
    let offsets = kind.offsets();
    let arc = vdupq_n_u8((pattern / 2) as u8);
    let t = vdupq_n_u8(threshold);
    let one = vdupq_n_u8(1);
    let zero = vdupq_n_u8(0);
    let mut x = 3;
    while x + 16 + 3 <= width {
        let load = |(dx, dy): (i8, i8)| -> uint8x16_t {
            let start = (x as isize + dx as isize) as usize;
            let lanes = &rows[(3 + dy as isize) as usize][start..start + 16];
            // SAFETY: `lanes` holds 16 bytes.
            unsafe { vld1q_u8(lanes.as_ptr()) }
        };
        let v = load((0, 0));
        let hi = vqaddq_u8(v, t);
        let lo = vqsubq_u8(v, t);
        // The quick test (see `simd::row_candidates`).
        let side = |k: usize| {
            let c = load(offsets[k % pattern]);
            (vcgtq_u8(c, hi), vcgtq_u8(lo, c))
        };
        let quick = if kind == FastType::Type9_16 {
            let q = [side(0), side(4), side(8), side(12)];
            let (mut b, mut d) = (zero, zero);
            for i in 0..4 {
                b = vorrq_u8(b, vandq_u8(q[i].0, q[(i + 1) % 4].0));
                d = vorrq_u8(d, vandq_u8(q[i].1, q[(i + 1) % 4].1));
            }
            vorrq_u8(b, d)
        } else {
            let (a, b) = (side(0), side(8));
            vorrq_u8(vorrq_u8(a.0, a.1), vorrq_u8(b.0, b.1))
        };
        if vmaxvq_u8(quick) == 0 {
            x += 16;
            continue;
        }
        // The pair test (see `simd::row_candidates_for`).
        let (mut pass_bright, mut pass_dark) = (vdupq_n_u8(u8::MAX), vdupq_n_u8(u8::MAX));
        if P != 16 {
            for (a, b) in PREFILTER_PAIRS {
                let ((ba, da), (bb, db)) = (side(a), side(b));
                pass_bright = vandq_u8(pass_bright, vorrq_u8(ba, bb));
                pass_dark = vandq_u8(pass_dark, vorrq_u8(da, db));
            }
        }
        if vmaxvq_u8(vorrq_u8(pass_bright, pass_dark)) != 0 {
            let (mut run_bright, mut run_dark) = (zero, zero);
            let (mut best_bright, mut best_dark) = (zero, zero);
            for k in 0..steps {
                let (bright, dark) = side(k);
                run_bright = vandq_u8(vaddq_u8(run_bright, one), bright);
                run_dark = vandq_u8(vaddq_u8(run_dark, one), dark);
                best_bright = vmaxq_u8(best_bright, run_bright);
                best_dark = vmaxq_u8(best_dark, run_dark);
            }
            let corner = vorrq_u8(
                vandq_u8(pass_bright, vcgtq_u8(best_bright, arc)),
                vandq_u8(pass_dark, vcgtq_u8(best_dark, arc)),
            );
            if vmaxvq_u8(corner) != 0 {
                let mut lanes = [0u8; 16];
                // SAFETY: `lanes` holds 16 bytes.
                unsafe { vst1q_u8(lanes.as_mut_ptr(), corner) };
                for (lane, &m) in lanes.iter().enumerate() {
                    if m != 0 {
                        out.push((x + lane) as u32);
                    }
                }
            }
        }
        x += 16;
    }
    x
}
