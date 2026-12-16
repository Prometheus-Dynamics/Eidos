#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The FAST row test on 32-bit ARM NEON (inline assembly, `.fpu neon`;
//! NEON detected at run time by `eidos_frame::armv7`).
//!
//! One asm block tests 16 centre pixels: for each of the `P + P / 2` arc
//! steps it loads the 16 circle points of that step, keeps per lane the
//! running and longest runs of brighter and of darker points (`run - mask`
//! counts on, `& mask` resets), and for the smaller circles applies
//! OpenCV's wrapped pair test. Integer logic only, so the corners are the
//! scalar test's. The 9/16 scores stay with the caller's scalar scorer.
//! Written, untested on board.

use alloc::vec::Vec;
use core::arch::asm;

use super::{FastType, OFFSETS_8, OFFSETS_12, OFFSETS_16, PREFILTER_PAIRS};
use eidos_frame::armv7::available;

/// Tests the centre row's columns `3..` in blocks of 16 while a block fits
/// before `width - 3`; appends corner columns to `out` and returns the
/// first untested column (3 without NEON).
pub(crate) fn row_candidates(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
) -> usize {
    if !available() || rows.iter().any(|row| row.len() < width) {
        return 3;
    }
    let offsets: &[(i8, i8)] = match kind {
        FastType::Type9_16 => &OFFSETS_16,
        FastType::Type7_12 => &OFFSETS_12,
        FastType::Type5_8 => &OFFSETS_8,
    };
    let p = offsets.len();
    let point = |k: usize| -> usize {
        let (dx, dy) = offsets[k % p];
        (rows[(3 + dy as isize) as usize].as_ptr() as usize).wrapping_add(dx as isize as usize)
    };
    // The circle point of each arc step, and the pair test's points (only
    // the smaller circles run it: a 9-arc on 16 points implies it), as
    // addresses before the column is added.
    let steps = p + p / 2;
    let mut arc = [0usize; 24];
    for (k, address) in arc.iter_mut().enumerate().take(steps) {
        *address = point(k);
    }
    let mut pairs = [0usize; 16];
    let pair_count = if p == 16 { 0 } else { PREFILTER_PAIRS.len() };
    for (i, &(a, b)) in PREFILTER_PAIRS.iter().enumerate().take(pair_count) {
        pairs[2 * i] = point(a);
        pairs[2 * i + 1] = point(b);
    }
    let centre = rows[3].as_ptr() as usize;
    let mut lanes = [0u8; 16];
    let mut x = 3;
    while x + 16 + 3 <= width {
        // SAFETY: NEON is present; every address plus `x` is a circle point
        // of a centre column in `x..x + 16`, whose 16 bytes stay inside its
        // row (`|dx| <= 3`, `x + 19 <= width`, rows of `width` bytes).
        let any = unsafe {
            block(
                centre + x,
                arc.as_ptr(),
                steps,
                pairs.as_ptr(),
                pair_count,
                x,
                threshold,
                (p / 2) as u8,
                lanes.as_mut_ptr(),
            )
        };
        if any {
            for (lane, &m) in lanes.iter().enumerate() {
                if m != 0 {
                    out.push((x + lane) as u32);
                }
            }
        }
        x += 16;
    }
    x
}

/// The corner mask of the 16 centre pixels at `centre` into `lanes`;
/// returns whether any lane is a corner.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
unsafe fn block(
    centre: usize,
    arc: *const usize,
    steps: usize,
    pairs: *const usize,
    pair_count: usize,
    x: usize,
    threshold: u8,
    half: u8,
    lanes: *mut u8,
) -> bool {
    let any: u32;
    asm!(
        ".fpu neon",
        "vld1.8 {{d0, d1}}, [{centre}]",
        "vdup.8 q15, {t}",
        "vdup.8 q14, {half}",
        "vqadd.u8 q1, q0, q15",
        "vqsub.u8 q2, q0, q15",
        "vmov.i8 q3, #0",
        "vmov.i8 q4, #0",
        "vmov.i8 q5, #0",
        "vmov.i8 q6, #0",
        // The arc steps: runs in q3 (brighter) and q4 (darker), longest in
        // q5 and q6.
        "2:",
        "ldr {t}, [{arc}], #4",
        "add {t}, {t}, {x}",
        "vld1.8 {{d14, d15}}, [{t}]",
        "vcgt.u8 q8, q7, q1",
        "vcgt.u8 q9, q2, q7",
        "vsub.i8 q3, q3, q8",
        "vand q3, q3, q8",
        "vsub.i8 q4, q4, q9",
        "vand q4, q4, q9",
        "vmax.u8 q5, q5, q3",
        "vmax.u8 q6, q6, q4",
        "subs {steps}, {steps}, #1",
        "bne 2b",
        // The pair test: q10 and q11 keep the lanes where every pair has a
        // brighter (darker) point.
        "vmov.i8 q10, #0xff",
        "vmov.i8 q11, #0xff",
        "cmp {pairs_left}, #0",
        "beq 4f",
        "3:",
        "ldr {t}, [{pairs}], #4",
        "add {t}, {t}, {x}",
        "vld1.8 {{d14, d15}}, [{t}]",
        "ldr {t}, [{pairs}], #4",
        "add {t}, {t}, {x}",
        "vld1.8 {{d24, d25}}, [{t}]",
        "vcgt.u8 q8, q7, q1",
        "vcgt.u8 q9, q12, q1",
        "vorr q8, q8, q9",
        "vand q10, q10, q8",
        "vcgt.u8 q8, q2, q7",
        "vcgt.u8 q9, q2, q12",
        "vorr q8, q8, q9",
        "vand q11, q11, q8",
        "subs {pairs_left}, {pairs_left}, #1",
        "bne 3b",
        "4:",
        // corner = (pass_b & best_b > half) | (pass_d & best_d > half).
        "vcgt.u8 q5, q5, q14",
        "vcgt.u8 q6, q6, q14",
        "vand q5, q5, q10",
        "vand q6, q6, q11",
        "vorr q5, q5, q6",
        "vst1.8 {{d10, d11}}, [{lanes}]",
        "vorr d10, d10, d11",
        "vmov {t}, {half}, d10",
        "orr {half}, {half}, {t}",
        centre = in(reg) centre,
        arc = inout(reg) arc => _,
        steps = inout(reg) steps => _,
        pairs = inout(reg) pairs => _,
        pairs_left = inout(reg) pair_count => _,
        x = in(reg) x,
        // The threshold's register is the loops' address scratch, and
        // `half`'s returns whether any lane is a corner.
        t = inout(reg) u32::from(threshold) => _,
        half = inout(reg) u32::from(half) => any,
        lanes = in(reg) lanes,
        // `d` clobbers: a `q` clobber does not mark the aliased `d`/`s`
        // registers on this target, where the compiler keeps floats.
        out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _,
        out("d8") _, out("d9") _, out("d10") _, out("d11") _, out("d12") _, out("d13") _, out("d14") _, out("d15") _,
        out("d16") _, out("d17") _, out("d18") _, out("d19") _, out("d20") _, out("d21") _, out("d22") _, out("d23") _,
        out("d24") _, out("d25") _, out("d28") _, out("d29") _, out("d30") _, out("d31") _,
        options(nostack),
    );
    any != 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fast::tests::kernel_matches_scalar_before_its_tail;

    /// The ARMv7 row kernel (16 lanes) matches the scalar corners before
    /// the column it leaves, on widths that are not multiples of 16; it
    /// covers no column without NEON.
    #[test]
    fn armv7_fast_matches_scalar_corners_before_tail() {
        crate::accel::conform(
            "eidos.features.fast",
            daedalus_accel::Backend::Neon32,
            || {
                let covered = kernel_matches_scalar_before_its_tail(&row_candidates);
                assert_eq!(covered > 0, available(), "columns covered: {covered}");
            },
        );
    }
}
