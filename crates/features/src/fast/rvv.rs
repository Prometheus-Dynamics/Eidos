#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The FAST row test in RVV 1.0 (inline assembly in `.option arch, +v`,
//! the V bit read from `AT_HWCAP` by `eidos_frame::rvv`).
//!
//! One asm block tests a strip of up to 64 centre pixels at e8/m1: the
//! quick test (the four compass points of the 16-point circle, or the
//! first and ninth point of the smaller circles) leaves a strip with no
//! candidate early; the smaller circles then need OpenCV's wrapped pairs;
//! the arc test keeps, per lane, the longest run of consecutive brighter
//! and darker circle points over `P + P / 2 + 1` steps. Integer logic only,
//! so the corners are exactly the scalar test's. Nothing depends on VLEN
//! (a strip is at most 64 lanes, the 64 bits of the mask word).

use alloc::vec::Vec;
use core::arch::asm;

use super::{FastType, PREFILTER_PAIRS};
use eidos_frame::rvv::available;

/// Lanes of one strip at most: the bits of the mask word.
const STRIP: usize = 64;

/// The circle point `k` (modulo the pattern) of `rows`, as an address
/// before the column is added.
fn point(rows: &[&[u8]; 7], offsets: &[(i8, i8)], k: usize) -> usize {
    let (dx, dy) = offsets[k % offsets.len()];
    (rows[(3 + dy as isize) as usize].as_ptr() as usize).wrapping_add(dx as isize as usize)
}

/// Tests the centre row's columns `3..width - 3`; appends corner columns
/// to `out` and returns the first untested column (3 without V).
pub(crate) fn row_candidates(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
) -> usize {
    row_candidates_with(rows, width, threshold, kind, out, eidos_frame::rvv::zbb())
}

/// The corner columns of a strip's mask, lowest first.
#[inline(always)]
fn push_lanes(out: &mut Vec<u32>, x: usize, mut mask: u64) {
    while mask != 0 {
        out.push((x + mask.trailing_zeros() as usize) as u32);
        mask &= mask - 1;
    }
}

/// [`push_lanes`] with Zbb: `ctz` is one instruction (about a dozen
/// without it). Written, untested on board.
///
/// # Safety
/// The core implements Zbb.
#[target_feature(enable = "zbb")]
unsafe fn push_lanes_zbb(out: &mut Vec<u32>, x: usize, mask: u64) {
    push_lanes(out, x, mask);
}

/// [`row_candidates`], reading the strip masks with Zbb's `ctz` when `zbb`
/// (the core must implement it).
pub(crate) fn row_candidates_with(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
    zbb: bool,
) -> usize {
    let end = width.saturating_sub(3);
    if end <= 3 || !available() {
        return 3;
    }
    let offsets = kind.offsets();
    let pattern = offsets.len();
    let steps = pattern + pattern / 2 + 1;
    // Addresses (before the column) of the arc steps, the quick points and
    // the wrapped pairs.
    let mut arc = [0usize; 25];
    for (k, a) in arc.iter_mut().enumerate().take(steps) {
        *a = point(rows, offsets, k);
    }
    let quick: [usize; 4] = if pattern == 16 {
        [0, 4, 8, 12].map(|k| point(rows, offsets, k))
    } else {
        [0, 8, 0, 8].map(|k| point(rows, offsets, k))
    };
    let mut pairs = [0usize; 16];
    for (j, &(a, b)) in PREFILTER_PAIRS.iter().enumerate() {
        pairs[2 * j] = point(rows, offsets, a);
        pairs[2 * j + 1] = point(rows, offsets, b);
    }
    let centre = rows[3].as_ptr() as usize;
    let mut x = 3;
    while x < end {
        let n = (end - x).min(STRIP);
        let mut mask = 0u64;
        // SAFETY: V is present (checked above); every address read is a
        // circle point of a centre column in `x..x + n`, inside its row
        // (`3 <= x` and `x + n <= width - 3`, offsets within 3).
        let vl = unsafe {
            strip(
                centre + x,
                x,
                n,
                threshold,
                &quick,
                pattern == 16,
                &pairs,
                &arc[..steps],
                (pattern / 2) as u8,
                &mut mask,
            )
        };
        // `vsm.v` stores whole bytes and the tail bits past `vl` are
        // agnostic: keep the tested lanes only.
        if vl < STRIP {
            mask &= (1u64 << vl) - 1;
        }
        if zbb {
            // SAFETY: the caller passes `zbb` only where the core has Zbb.
            unsafe { push_lanes_zbb(out, x, mask) };
        } else {
            push_lanes(out, x, mask);
        }
        x += vl;
    }
    end
}

/// One strip of `n` lanes (at most 64) from column `x`; writes the corner
/// lanes' bits to `mask` and returns the lanes tested.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
unsafe fn strip(
    centre: usize,
    x: usize,
    n: usize,
    threshold: u8,
    quick: &[usize; 4],
    compass: bool,
    pairs: &[usize; 16],
    arc: &[usize],
    half: u8,
    mask: &mut u64,
) -> usize {
    let vl: usize;
    asm!(
        ".option push",
        ".option arch, +v",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "vle8.v v1, ({centre})",
        "vsaddu.vx v2, v1, {t}",
        "vssubu.vx v3, v1, {t}",
        // The quick test: brighter (hi < c) and darker (c < lo) at the
        // four quick points into v12..v19.
        "ld {p}, 0({quick})",
        "add {p}, {p}, {x}",
        "vle8.v v8, ({p})",
        "vmsltu.vv v12, v2, v8",
        "vmsltu.vv v13, v8, v3",
        "ld {p}, 8({quick})",
        "add {p}, {p}, {x}",
        "vle8.v v8, ({p})",
        "vmsltu.vv v14, v2, v8",
        "vmsltu.vv v15, v8, v3",
        "ld {p}, 16({quick})",
        "add {p}, {p}, {x}",
        "vle8.v v8, ({p})",
        "vmsltu.vv v16, v2, v8",
        "vmsltu.vv v17, v8, v3",
        "ld {p}, 24({quick})",
        "add {p}, {p}, {x}",
        "vle8.v v8, ({p})",
        "vmsltu.vv v18, v2, v8",
        "vmsltu.vv v19, v8, v3",
        "beqz {compass}, 2f",
        // 9 of 16: two neighbouring compass points on one side.
        "vmand.mm v20, v12, v14",
        "vmand.mm v21, v14, v16",
        "vmor.mm v20, v20, v21",
        "vmand.mm v21, v16, v18",
        "vmor.mm v20, v20, v21",
        "vmand.mm v21, v18, v12",
        "vmor.mm v20, v20, v21",
        "vmand.mm v21, v13, v15",
        "vmor.mm v20, v20, v21",
        "vmand.mm v21, v15, v17",
        "vmor.mm v20, v20, v21",
        "vmand.mm v21, v17, v19",
        "vmor.mm v20, v20, v21",
        "vmand.mm v21, v19, v13",
        "vmor.mm v20, v20, v21",
        "vcpop.m {p}, v20",
        "beqz {p}, 8f",
        // The arc implies OpenCV's pairs on 16 points: pass all lanes.
        "vmset.m v10",
        "vmset.m v11",
        "j 4f",
        "2:",
        // The smaller circles: any side at the first or ninth point.
        "vmor.mm v20, v12, v13",
        "vmor.mm v20, v20, v14",
        "vmor.mm v20, v20, v15",
        "vcpop.m {p}, v20",
        "beqz {p}, 8f",
        // OpenCV's wrapped pairs: each pair has a brighter (darker) point.
        "vmset.m v10",
        "vmset.m v11",
        "li {k}, 8",
        "mv {q}, {pairs}",
        "3:",
        "ld {p}, 0({q})",
        "add {p}, {p}, {x}",
        "vle8.v v8, ({p})",
        "vmsltu.vv v12, v2, v8",
        "vmsltu.vv v13, v8, v3",
        "ld {p}, 8({q})",
        "add {p}, {p}, {x}",
        "vle8.v v8, ({p})",
        "vmsltu.vv v14, v2, v8",
        "vmsltu.vv v15, v8, v3",
        "vmor.mm v12, v12, v14",
        "vmor.mm v13, v13, v15",
        "vmand.mm v10, v10, v12",
        "vmand.mm v11, v11, v13",
        "addi {q}, {q}, 16",
        "addi {k}, {k}, -1",
        "bnez {k}, 3b",
        "vmor.mm v20, v10, v11",
        "vcpop.m {p}, v20",
        "beqz {p}, 8f",
        "4:",
        // The arc: runs of brighter (v4) and darker (v5) points, their
        // maxima in v6 and v7.
        "vmv.v.i v4, 0",
        "vmv.v.i v5, 0",
        "vmv.v.i v6, 0",
        "vmv.v.i v7, 0",
        "mv {k}, {steps}",
        "mv {q}, {arc}",
        "5:",
        "ld {p}, 0({q})",
        "add {p}, {p}, {x}",
        "vle8.v v8, ({p})",
        "vadd.vi v4, v4, 1",
        "vadd.vi v5, v5, 1",
        "vmsleu.vv v0, v8, v2",
        "vmerge.vim v4, v4, 0, v0",
        "vmsleu.vv v0, v3, v8",
        "vmerge.vim v5, v5, 0, v0",
        "vmaxu.vv v6, v6, v4",
        "vmaxu.vv v7, v7, v5",
        "addi {q}, {q}, 8",
        "addi {k}, {k}, -1",
        "bnez {k}, 5b",
        "vmsgtu.vx v12, v6, {half}",
        "vmsgtu.vx v13, v7, {half}",
        "vmand.mm v12, v12, v10",
        "vmand.mm v13, v13, v11",
        "vmor.mm v20, v12, v13",
        "vsm.v v20, ({mask})",
        "j 9f",
        "8:",
        "vmclr.m v20",
        "vsm.v v20, ({mask})",
        "9:",
        ".option pop",
        vl = out(reg) vl,
        n = in(reg) n,
        centre = in(reg) centre,
        t = in(reg) usize::from(threshold),
        quick = in(reg) quick.as_ptr(),
        x = in(reg) x,
        compass = in(reg) usize::from(compass),
        pairs = in(reg) pairs.as_ptr(),
        steps = in(reg) arc.len(),
        arc = in(reg) arc.as_ptr(),
        half = in(reg) usize::from(half),
        mask = in(reg) mask as *mut u64,
        p = out(reg) _,
        q = out(reg) _,
        k = out(reg) _,
        out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _,
        out("v6") _, out("v7") _, out("v8") _, out("v10") _, out("v11") _, out("v12") _,
        out("v13") _, out("v14") _, out("v15") _, out("v16") _, out("v17") _, out("v18") _,
        out("v19") _, out("v20") _, out("v21") _,
        options(nostack),
    );
    vl
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fast::tests::kernel_matches_scalar_before_its_tail;

    /// The RVV row kernel matches the scalar corners before the column it
    /// leaves (every column with V, none without), on widths around every
    /// strip and lane count, for the three circles.
    #[test]
    fn rvv_fast_matches_scalar_corners_before_tail() {
        crate::accel::conform("eidos.features.fast", daedalus_accel::Backend::Rvv, || {
            let covered = kernel_matches_scalar_before_its_tail(&|r, w, t, k, o| {
                row_candidates_with(r, w, t, k, o, false)
            });
            assert_eq!(
                covered > 0,
                available(),
                "the RVV kernel covers columns with V only"
            );
        });
    }

    /// The same with the strip masks read through Zbb's `ctz` (recorded as
    /// the `rvv+zbb` evidence).
    #[test]
    fn zbb_fast_matches_scalar_corners_before_tail() {
        let zbb = eidos_frame::rvv::zbb();
        crate::accel::conform_variant(
            "eidos.features.fast",
            daedalus_accel::Backend::Rvv,
            "zbb",
            &[daedalus_accel::Ext::Zbb],
            zbb && available(),
            || {
                if zbb {
                    kernel_matches_scalar_before_its_tail(&|r, w, t, k, o| {
                        row_candidates_with(r, w, t, k, o, true)
                    });
                }
            },
        );
    }
}
