//! The FAST row test on portable 16-lane vectors (`wide`).

use alloc::vec::Vec;

use super::{FastType, PREFILTER_PAIRS};
use wide::u8x16;

/// Tests the centre row's columns `3..` in blocks of 16 while a block fits
/// before `width - 3`; appends corner columns to `out` and returns the
/// first untested column.
pub(crate) fn row_candidates(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
) -> usize {
    match kind {
        FastType::Type9_16 => row_candidates_for::<16>(rows, width, threshold, kind, out),
        FastType::Type7_12 => row_candidates_for::<12>(rows, width, threshold, kind, out),
        FastType::Type5_8 => row_candidates_for::<8>(rows, width, threshold, kind, out),
    }
}

/// `P` is `kind`'s circle size, a constant so the mask loops unroll.
fn row_candidates_for<const P: usize>(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
) -> usize {
    let pattern = P;
    let arc = u8x16::splat((pattern / 2) as u8);
    let steps = pattern + pattern / 2 + 1;
    let offsets = kind.offsets();
    let t = u8x16::splat(threshold);
    let one = u8x16::splat(1);
    let mut x = 3;
    while x + 16 + 3 <= width {
        let load = |(dx, dy): (i8, i8)| {
            let start = (x as isize + dx as isize) as usize;
            let row = rows[(3 + dy as isize) as usize];
            u8x16::new(row[start..start + 16].try_into().expect("16 lanes"))
        };
        let v = load((0, 0));
        let hi = v.saturating_add(t);
        let lo = v.saturating_sub(t);
        // The quick test (necessary for a corner): two neighbouring quarter
        // points on one side for 9 of 16, the first pair for the others.
        let side = |k: usize| {
            let c = load(offsets[k % pattern]);
            (c.simd_gt(hi), lo.simd_gt(c))
        };
        let quick = if kind == FastType::Type9_16 {
            let q = [side(0), side(4), side(8), side(12)];
            let (mut b, mut d) = (u8x16::ZERO, u8x16::ZERO);
            for i in 0..4 {
                b |= q[i].0 & q[(i + 1) % 4].0;
                d |= q[i].1 & q[(i + 1) % 4].1;
            }
            b | d
        } else {
            let (a, b) = (side(0), side(8));
            a.0 | a.1 | b.0 | b.1
        };
        if quick.to_bitmask() == 0 {
            x += 16;
            continue;
        }
        // The pair test: implied by a 9-arc on the 16-point circle, so only
        // the smaller circles (whose wrapped pairs OpenCV keeps) run it.
        let (mut pass_bright, mut pass_dark) = (u8x16::MAX, u8x16::MAX);
        if P != 16 {
            for (a, b) in PREFILTER_PAIRS {
                let ((ba, da), (bb, db)) = (side(a), side(b));
                pass_bright &= ba | bb;
                pass_dark &= da | db;
            }
        }
        if (pass_bright | pass_dark).to_bitmask() != 0 {
            let (mut run_bright, mut run_dark) = (u8x16::ZERO, u8x16::ZERO);
            let (mut best_bright, mut best_dark) = (u8x16::ZERO, u8x16::ZERO);
            for k in 0..steps {
                let (bright, dark) = side(k);
                run_bright = (run_bright + one) & bright;
                run_dark = (run_dark + one) & dark;
                best_bright = best_bright.max(run_bright);
                best_dark = best_dark.max(run_dark);
            }
            let corner =
                (pass_bright & best_bright.simd_gt(arc)) | (pass_dark & best_dark.simd_gt(arc));
            let mut bits = corner.to_bitmask();
            while bits != 0 {
                out.push(x as u32 + bits.trailing_zeros());
                bits &= bits - 1;
            }
        }
        x += 16;
    }
    x
}
