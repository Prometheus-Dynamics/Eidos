#![allow(unsafe_code)]
//! The FAST row test on NEON (16 lanes): the circle read through the seven
//! row pointers (bounds checked once per row) with constant offsets, the
//! arc loop unrolled, both sides counted in one loop, and the 9/16 corners
//! scored in the kernel.

use alloc::vec::Vec;

use core::arch::aarch64::{
    uint8x16_t, vandq_u8, vcgtq_u8, vdupq_n_u8, vextq_u8, vld1q_u8, vmaxq_u8, vmaxvq_u8, vminq_u8,
    vorrq_u8, vqaddq_u8, vqsubq_u8, vst1q_u8, vsubq_u8,
};

use super::{FastType, OFFSETS_8, OFFSETS_12, OFFSETS_16, PREFILTER_PAIRS};

/// A circle's offsets repeated to 16 entries (OpenCV's wrapped table).
const fn wrapped<const P: usize>(offsets: [(i8, i8); P]) -> [(i8, i8); 16] {
    let mut out = [(0, 0); 16];
    let mut k = 0;
    while k < 16 {
        out[k] = offsets[k % P];
        k += 1;
    }
    out
}

const OFFSETS_12_WRAPPED: [(i8, i8); 16] = wrapped(OFFSETS_12);
const OFFSETS_8_WRAPPED: [(i8, i8); 16] = wrapped(OFFSETS_8);

/// Runs `$body` with `$k` bound to the constants `0..24` in turn, so the
/// circle offsets the body indexes fold into the loads.
macro_rules! unrolled_steps {
    ($k:ident, $body:block) => {
        unrolled_steps!(@ $k, $body, 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23)
    };
    (@ $k:ident, $body:block, $($i:literal)*) => {
        $({
            let $k: usize = $i;
            $body
        })*
    };
}

/// See `simd::row_candidates`; returns the first untested column and the
/// column up to which the corners' scores are written into `scores` (the
/// 9/16 corners are scored here).
pub(crate) fn row_candidates(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
    scores: Option<&mut [u8]>,
) -> (usize, usize) {
    // SAFETY: NEON is part of the AArch64 baseline.
    let x = unsafe {
        match kind {
            FastType::Type9_16 => {
                row_candidates_neon::<16>(rows, width, threshold, kind, out, scores)
            }
            FastType::Type7_12 => {
                row_candidates_neon::<12>(rows, width, threshold, kind, out, None)
            }
            FastType::Type5_8 => row_candidates_neon::<8>(rows, width, threshold, kind, out, None),
        }
    };
    (x, if kind == FastType::Type9_16 { x } else { 3 })
}

/// `P` is `kind`'s circle size, a constant so the offsets fold and the
/// loops unroll.
#[target_feature(enable = "neon")]
unsafe fn row_candidates_neon<const P: usize>(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
    mut scores: Option<&mut [u8]>,
) -> usize {
    // A run of `P / 2 + 1` on the circle shows within `P + P / 2` steps.
    let steps = P + P / 2;
    let offsets: &[(i8, i8); 16] = match P {
        16 => &OFFSETS_16,
        12 => &OFFSETS_12_WRAPPED,
        _ => &OFFSETS_8_WRAPPED,
    };
    if rows.iter().any(|row| row.len() < width) {
        return 3;
    }
    let base = rows.map(|row| row.as_ptr());
    let arc = vdupq_n_u8((P / 2) as u8);
    let t = vdupq_n_u8(threshold);
    let zero = vdupq_n_u8(0);
    let mut x = 3;
    while x + 16 + 3 <= width {
        let load = |k: usize| -> uint8x16_t {
            let (dx, dy) = offsets[k % 16];
            let start = (x as isize + dx as isize) as usize;
            // SAFETY: `start + 16 <= x + 19 <= width` (`|dx| <= 3`) and every
            // row holds `width` bytes (checked above).
            unsafe { vld1q_u8(base[(3 + dy as isize) as usize].add(start)) }
        };
        // SAFETY: as in `load`, with `dx = 0` and the centre row.
        let v = unsafe { vld1q_u8(base[3].add(x)) };
        let hi = vqaddq_u8(v, t);
        let lo = vqsubq_u8(v, t);
        let side = |k: usize| {
            let c = load(k);
            (vcgtq_u8(c, hi), vcgtq_u8(lo, c))
        };
        // The quick test (see `simd::row_candidates`), per side.
        let (quick_bright, quick_dark) = if kind == FastType::Type9_16 {
            let q = [side(0), side(4), side(8), side(12)];
            let (mut b, mut d) = (zero, zero);
            for i in 0..4 {
                b = vorrq_u8(b, vandq_u8(q[i].0, q[(i + 1) % 4].0));
                d = vorrq_u8(d, vandq_u8(q[i].1, q[(i + 1) % 4].1));
            }
            (b, d)
        } else {
            let (a, b) = (side(0), side(8));
            (vorrq_u8(a.0, b.0), vorrq_u8(a.1, b.1))
        };
        let (any_bright, any_dark) = (vmaxvq_u8(quick_bright) != 0, vmaxvq_u8(quick_dark) != 0);
        if !any_bright && !any_dark {
            x += 16;
            continue;
        }
        // The pair test: implied by a 9-arc on the 16-point circle, so only
        // the smaller circles (whose wrapped pairs OpenCV keeps) run it.
        let (mut pass_bright, mut pass_dark) = (vdupq_n_u8(u8::MAX), vdupq_n_u8(u8::MAX));
        if P != 16 {
            for (a, b) in PREFILTER_PAIRS {
                let ((ba, da), (bb, db)) = (side(a), side(b));
                pass_bright = vandq_u8(pass_bright, vorrq_u8(ba, bb));
                pass_dark = vandq_u8(pass_dark, vorrq_u8(da, db));
            }
        }
        // Longest runs per side (`run - mask` counts on, `& mask` resets);
        // a side no lane passes the quick test on is skipped.
        let (mut best_bright, mut best_dark) = (zero, zero);
        if any_bright && any_dark {
            let (mut run_bright, mut run_dark) = (zero, zero);
            unrolled_steps!(k, {
                if k < steps {
                    let c = load(k % P);
                    let (bright, dark) = (vcgtq_u8(c, hi), vcgtq_u8(lo, c));
                    run_bright = vandq_u8(vsubq_u8(run_bright, bright), bright);
                    run_dark = vandq_u8(vsubq_u8(run_dark, dark), dark);
                    best_bright = vmaxq_u8(best_bright, run_bright);
                    best_dark = vmaxq_u8(best_dark, run_dark);
                }
            });
        } else if any_bright {
            let mut run = zero;
            unrolled_steps!(k, {
                if k < steps {
                    let mask = vcgtq_u8(load(k % P), hi);
                    run = vandq_u8(vsubq_u8(run, mask), mask);
                    best_bright = vmaxq_u8(best_bright, run);
                }
            });
        } else {
            let mut run = zero;
            unrolled_steps!(k, {
                if k < steps {
                    let mask = vcgtq_u8(lo, load(k % P));
                    run = vandq_u8(vsubq_u8(run, mask), mask);
                    best_dark = vmaxq_u8(best_dark, run);
                }
            });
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
                    let column = x + lane;
                    out.push(column as u32);
                    if P == 16
                        && let Some(scores) = scores.as_deref_mut()
                    {
                        scores[column] = corner_score_16(&base, column, threshold);
                    }
                }
            }
        }
        x += 16;
    }
    x
}

/// `corner_score` of the 9-of-16 corner in column `x` of the centre row:
/// with `d = v - c` and `b = c - v` saturated at 0 for the circle points
/// `c`, the score is `max(t, max over 9-arcs of min d, max over 9-arcs of
/// min b) - 1` (negative arc minima lose to `t >= 0` either way). Byte
/// rotations of each side's 16 differences walk the circle.
#[target_feature(enable = "neon")]
fn corner_score_16(base: &[*const u8; 7], x: usize, threshold: u8) -> u8 {
    let c: [u8; 16] = core::array::from_fn(|k| {
        let (dx, dy) = OFFSETS_16[k];
        // SAFETY: the caller's column has the circle inside the rows
        // (`3 <= x < width - 3`, rows of `width` bytes).
        unsafe { *base[(3 + dy as isize) as usize].add((x as isize + dx as isize) as usize) }
    });
    // SAFETY: as above, for the centre.
    let v = vdupq_n_u8(unsafe { *base[3].add(x) });
    // SAFETY: `c` holds 16 bytes.
    let c = unsafe { vld1q_u8(c.as_ptr()) };
    let arcs = |d: uint8x16_t| {
        let w2 = vminq_u8(d, vextq_u8::<1>(d, d));
        let w4 = vminq_u8(w2, vextq_u8::<2>(w2, w2));
        let w8 = vminq_u8(w4, vextq_u8::<4>(w4, w4));
        vminq_u8(w8, vextq_u8::<8>(d, d))
    };
    let best = vmaxvq_u8(vmaxq_u8(arcs(vqsubq_u8(v, c)), arcs(vqsubq_u8(c, v))));
    best.max(threshold).wrapping_sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fast::tests::kernel_matches_scalar_before_its_tail;

    /// The NEON row kernel (16 lanes) matches the scalar corners before the
    /// column it leaves, on widths that are not multiples of 16 or 32.
    #[test]
    fn neon_fast_matches_scalar_corners_before_tail() {
        crate::accel::conform(
            "eidos.features.fast",
            daedalus_accel::Backend::Neon64,
            || {
                let covered =
                    kernel_matches_scalar_before_its_tail(&|rows, width, threshold, kind, out| {
                        row_candidates(rows, width, threshold, kind, out, None).0
                    });
                assert!(covered > 0, "the NEON kernel covered no columns");
            },
        );
    }
}
