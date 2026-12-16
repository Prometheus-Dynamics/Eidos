#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! RVV 1.0 kernels for the mask ops on riscv64 (opt-in `rvv` feature, inline
//! assembly in `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`). Written, untested on board.
//!
//! - `mask.copy`: the rows as `vle8` / `vse8` strips at LMUL 8 (the riscv64
//!   musl `memcpy` is a scalar loop).
//! - `mask.reconstruct_morphology`: the binary reconstruction as a scanline
//!   fill. The seeds are the runs of `marker & mask`; each run is grown to
//!   the full unmarked `mask` run around it by vector compares (`vfirst.m`
//!   forward, a masked index maximum backward) and marked with one vector
//!   store, and the rows above and below are searched for unmarked `mask`
//!   runs touching it (4-connected: the run's columns; 8-connected: one more
//!   on each side). The marked set is the set of `mask` pixels connected to a
//!   seed, which is what the scalar breadth-first search marks, so the
//!   output is the scalar output.

use crate::EidosResult;
use alloc::vec::Vec;
use core::arch::asm;
use eidos_core::FrameLeaseCompat as _;
use eidos_core::{EidosError, MaskFrame};
use eidos_frame::row_execution::ExecutionSummary;
use eidos_frame::rvv::available;

/// The RVV form of `copy_mask_rows`, or `None` without V.
pub(crate) fn copy_mask_rows(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    roi: Option<eidos_frame::FrameRoi>,
) -> Option<EidosResult<(eidos_frame::FrameRoi, ExecutionSummary)>> {
    if !available() {
        return None;
    }
    Some(copy_rows(src, dst, roi))
}

fn copy_rows(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    roi: Option<eidos_frame::FrameRoi>,
) -> EidosResult<(eidos_frame::FrameRoi, ExecutionSummary)> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let bounds = eidos_frame::FrameRoi {
        x: 0,
        y: 0,
        width: src_rows.row_bytes() as u32,
        height: src_rows.len() as u32,
    };
    let roi = match roi {
        Some(roi) => {
            super::baseline::validate_roi(bounds, roi)?;
            roi
        }
        None => bounds,
    };
    let (x0, width) = (roi.x as usize, roi.width as usize);
    let (y0, y1) = (roi.y as usize, (roi.y + roi.height) as usize);
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let mut missing = false;
    dst_rows.for_each_row_mut(|y, mut row| {
        if !(y0..y1).contains(&y) {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            missing = true;
            return;
        };
        let (from, to) = (
            &src_row.data()[x0..x0 + width],
            &mut row.data()[x0..x0 + width],
        );
        copy_row(from, to);
    });
    if missing {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "mask copy source row is outside data",
        });
    }
    Ok((roi, ExecutionSummary::serial()))
}

/// `dst.copy_from_slice(src)` as RVV strips.
pub(crate) fn copy_row(src: &[u8], dst: &mut [u8]) {
    assert_eq!(src.len(), dst.len(), "copy rows have one length");
    if !src.is_empty() {
        // SAFETY: callers reach this only where V is present; both rows hold
        // `src.len()` bytes and do not overlap (`&` and `&mut`).
        unsafe { copy_loop(src.as_ptr(), dst.as_mut_ptr(), src.len()) };
    }
}

// ---------------------------------------------------------------- reconstruction

/// The RVV form of `reconstruct_mask_rows`' propagation: `current` (zeroed,
/// `width * height`) gets 255 at every `mask` pixel connected to a pixel set
/// in both `marker` and `mask`. `stack` is the run stack (cleared, reused).
/// `None` without V.
pub(crate) fn reconstruct<'a>(
    marker: impl Fn(usize) -> Option<&'a [u8]>,
    mask: impl Fn(usize) -> Option<&'a [u8]> + Copy,
    width: usize,
    height: usize,
    eight: bool,
    current: &mut [u8],
    stack: &mut Vec<u32>,
) -> Option<()> {
    // Rows that do not exist are the scalar path's error to report.
    if !available() || (0..height).any(|y| marker(y).is_none() || mask(y).is_none()) {
        return None;
    }
    stack.clear();
    if width == 0 {
        return Some(());
    }
    let mask_row_at = move |y: usize| &mask(y).expect("checked above")[..width];
    for y in 0..height {
        let (marker_row, mask_row) = (&marker(y).expect("checked above")[..width], mask_row_at(y));
        let mut x = 0usize;
        while x < width {
            // SAFETY: V is present; `x < width` and every row holds `width` bytes.
            let seed = x + unsafe {
                first_seed_loop(
                    marker_row.as_ptr().add(x),
                    mask_row.as_ptr().add(x),
                    width - x,
                )
            };
            if seed >= width {
                break;
            }
            let row = &mut current[y * width..(y + 1) * width];
            if row[seed] != 0 {
                // Already reached from an earlier seed: skip its marked run.
                // SAFETY: as above.
                x = seed + unsafe { first_unset_loop(row.as_ptr().add(seed), width - seed) };
                continue;
            }
            let (start, end) = grow_run(mask_row, row, seed);
            stack.extend([y as u32, start as u32, end as u32]);
            flood(mask_row_at, width, height, eight, current, stack);
            x = end;
        }
    }
    Some(())
}

/// Marks the unmarked `mask` run around `x` (unmarked and set) in `marks`;
/// returns its half-open extent.
fn grow_run(mask: &[u8], marks: &mut [u8], x: usize) -> (usize, usize) {
    let n = mask.len();
    // SAFETY: V is present (the caller checked); all spans lie in both rows.
    unsafe {
        let start = (last_unmarked_gap_loop(mask.as_ptr(), marks.as_ptr(), x) + 1) as usize;
        let end = x + first_unmarked_gap_loop(mask.as_ptr().add(x), marks.as_ptr().add(x), n - x);
        fill_loop(marks.as_mut_ptr().add(start), end - start, 255);
        (start, end)
    }
}

/// Pops runs `(y, start, end)` and marks the unmarked `mask` runs they touch
/// in the rows above and below, until the stack is empty.
fn flood<'a>(
    mask: impl Fn(usize) -> &'a [u8],
    width: usize,
    height: usize,
    eight: bool,
    current: &mut [u8],
    stack: &mut Vec<u32>,
) {
    while let (Some(end), Some(start), Some(y)) = (stack.pop(), stack.pop(), stack.pop()) {
        let (y, start, end) = (y as usize, start as usize, end as usize);
        let (lo, hi) = if eight {
            (start.saturating_sub(1), (end + 1).min(width))
        } else {
            (start, end)
        };
        for neighbor in [y.checked_sub(1), (y + 1 < height).then_some(y + 1)]
            .into_iter()
            .flatten()
        {
            let mask_row = mask(neighbor);
            let row = &mut current[neighbor * width..(neighbor + 1) * width];
            let mut x = lo;
            while x < hi {
                // SAFETY: V is present; `x < hi <= width`.
                let at = x + unsafe {
                    first_unmarked_set_loop(mask_row.as_ptr().add(x), row.as_ptr().add(x), hi - x)
                };
                if at >= hi {
                    break;
                }
                let (run_start, run_end) = grow_run(mask_row, row, at);
                stack.extend([neighbor as u32, run_start as u32, run_end as u32]);
                x = run_end;
            }
        }
    }
}

// ---------------------------------------------------------------- asm

#[inline(never)]
unsafe fn copy_loop(src: *const u8, dst: *mut u8, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vle8.v v8, ({src})",
        "vse8.v v8, ({dst})",
        "add {src}, {src}, {vl}",
        "add {dst}, {dst}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        options(nostack),
    );
}

/// The first `i < n` with `a[i] != 0` and `b[i] != 0`; `n` if none.
#[inline(never)]
unsafe fn first_seed_loop(a: *const u8, b: *const u8, n: usize) -> usize {
    first_loop::<0>(a, b, n)
}

/// The first `i < n` with `mask[i] != 0` and `marks[i] == 0`; `n` if none.
#[inline(never)]
unsafe fn first_unmarked_set_loop(mask: *const u8, marks: *const u8, n: usize) -> usize {
    first_loop::<1>(mask, marks, n)
}

/// The first `i < n` with `mask[i] == 0` or `marks[i] != 0`; `n` if none.
#[inline(never)]
unsafe fn first_unmarked_gap_loop(mask: *const u8, marks: *const u8, n: usize) -> usize {
    first_loop::<2>(mask, marks, n)
}

/// The first `i < n` with `a[i] == 0`; `n` if none (`b` unused).
#[inline(never)]
unsafe fn first_unset_loop(a: *const u8, n: usize) -> usize {
    first_loop::<3>(a, a, n)
}

/// The first index of a strip-mined byte predicate (`MODE`: 0 `a && b`,
/// 1 `a && !b`, 2 `!a || b`, 3 `!a`), `n` if none.
#[inline(always)]
unsafe fn first_loop<const MODE: u8>(a: *const u8, b: *const u8, n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let done: usize;
    asm!(
        ".option push",
        ".option arch, +v",
        "mv {done}, zero",
        "1:",
        "vsetvli {vl}, {rest}, e8, m8, ta, ma",
        "vle8.v v8, ({a})",
        "vle8.v v16, ({b})",
        "vmsne.vi v0, v8, 0",
        "vmsne.vi v1, v16, 0",
        "li {t}, 1",
        "beq {mode}, zero, 10f",
        "beq {mode}, {t}, 11f",
        "li {t}, 2",
        "beq {mode}, {t}, 12f",
        "vmnot.m v2, v0",
        "j 20f",
        "10:",
        "vmand.mm v2, v0, v1",
        "j 20f",
        "11:",
        "vmandn.mm v2, v0, v1",
        "j 20f",
        "12:",
        "vmorn.mm v2, v1, v0",
        "20:",
        "vfirst.m {at}, v2",
        "bgez {at}, 3f",
        "add {a}, {a}, {vl}",
        "add {b}, {b}, {vl}",
        "add {done}, {done}, {vl}",
        "sub {rest}, {rest}, {vl}",
        "bnez {rest}, 1b",
        "j 4f",
        "3:",
        "add {done}, {done}, {at}",
        "4:",
        ".option pop",
        vl = out(reg) _,
        at = out(reg) _,
        t = out(reg) _,
        done = out(reg) done,
        rest = inout(reg) n => _,
        a = inout(reg) a => _,
        b = inout(reg) b => _,
        mode = in(reg) usize::from(MODE),
        options(nostack),
    );
    done
}

/// The last `i < n` with `mask[i] == 0` or `marks[i] != 0`; -1 if none.
/// Strips of at most 128 bytes from the end (indices fit SEW 8), the index
/// found as the masked maximum of `vid`.
#[inline(never)]
unsafe fn last_unmarked_gap_loop(mask: *const u8, marks: *const u8, n: usize) -> isize {
    if n == 0 {
        return -1;
    }
    let found: isize;
    asm!(
        ".option push",
        ".option arch, +v",
        "1:",
        "mv {avl}, {n}",
        "bleu {n}, {cap}, 2f",
        "mv {avl}, {cap}",
        "2:",
        "vsetvli {vl}, {avl}, e8, m8, ta, ma",
        "sub {n}, {n}, {vl}",
        "add {t}, {mask}, {n}",
        "vle8.v v8, ({t})",
        "add {t}, {marks}, {n}",
        "vle8.v v16, ({t})",
        "vmsne.vi v1, v8, 0",
        "vmsne.vi v2, v16, 0",
        "vmorn.mm v0, v2, v1",
        "vcpop.m {t}, v0",
        "bnez {t}, 4f",
        "bnez {n}, 1b",
        "li {found}, -1",
        "j 5f",
        "4:",
        "vid.v v16",
        "vmv.s.x v24, zero",
        "vredmaxu.vs v24, v16, v24, v0.t",
        "vmv.x.s {t}, v24",
        "andi {t}, {t}, 255",
        "add {found}, {n}, {t}",
        "5:",
        ".option pop",
        avl = out(reg) _,
        vl = out(reg) _,
        t = out(reg) _,
        found = out(reg) found,
        cap = in(reg) 128usize,
        n = inout(reg) n => _,
        mask = in(reg) mask,
        marks = in(reg) marks,
        options(nostack),
    );
    found
}

#[inline(never)]
unsafe fn fill_loop(p: *mut u8, n: usize, value: u8) {
    if n == 0 {
        return;
    }
    asm!(
        ".option push",
        ".option arch, +v",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vmv.v.x v8, {value}",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vse8.v v8, ({p})",
        "add {p}, {p}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        n = inout(reg) n => _,
        p = inout(reg) p => _,
        value = in(reg) usize::from(value),
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec;

    fn bytes(seed: u64, n: usize, density: u64) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                if state % 16 < density {
                    state as u8 | 1
                } else {
                    0
                }
            })
            .collect()
    }

    /// The lane says whether V is present (`RVV_EXPECT_V`).
    #[test]
    fn lane_v_state_is_the_expected_one() {
        let Ok(expect) = std::env::var("RVV_EXPECT_V") else {
            return;
        };
        assert_eq!(available(), expect == "1");
    }

    #[test]
    fn rvv_copy_rows_match_scalar() {
        crate::accel::conform("eidos.mask.copy", daedalus_accel::Backend::Rvv, || {
            if !available() {
                return;
            }
            for n in (0..=70).chain([127, 128, 129, 255, 257, 511, 513, 1283]) {
                let src = bytes(n as u64 + 3, n, 9);
                let mut dst = vec![0x5au8; n];
                copy_row(&src, &mut dst);
                assert_eq!(dst, src, "n {n}");
            }
        });
    }

    /// The scalar breadth-first reconstruction (the `reconstruct_mask_rows`
    /// rule) on a `width * height` grid.
    fn reference(marker: &[u8], mask: &[u8], width: usize, height: usize, eight: bool) -> Vec<u8> {
        let mut current = vec![0u8; width * height];
        let mut queue = Vec::new();
        for i in 0..width * height {
            if marker[i] != 0 && mask[i] != 0 {
                current[i] = 255;
                queue.push(i);
            }
        }
        let mut head = 0;
        while head < queue.len() {
            let (x, y) = (queue[head] % width, queue[head] / width);
            head += 1;
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    if (dx == 0 && dy == 0) || (!eight && dx != 0 && dy != 0) {
                        continue;
                    }
                    let (xx, yy) = (x as i64 + dx, y as i64 + dy);
                    if xx < 0 || yy < 0 || xx >= width as i64 || yy >= height as i64 {
                        continue;
                    }
                    let j = yy as usize * width + xx as usize;
                    if current[j] == 0 && mask[j] != 0 {
                        current[j] = 255;
                        queue.push(j);
                    }
                }
            }
        }
        current
    }

    #[test]
    fn rvv_reconstruction_matches_scalar() {
        crate::accel::conform(
            "eidos.mask.reconstruct_morphology",
            daedalus_accel::Backend::Rvv,
            || {
                if !available() {
                    return;
                }
                let mut stack = Vec::new();
                for width in (1..=70).chain([127, 129, 257]) {
                    for height in [1usize, 2, 5, 17] {
                        for (mask_density, marker_density) in
                            [(9u64, 1u64), (12, 3), (15, 8), (6, 15)]
                        {
                            let mask =
                                bytes((width * 131 + height) as u64, width * height, mask_density);
                            let marker = bytes(
                                (width * 7 + height * 3) as u64,
                                width * height,
                                marker_density,
                            );
                            for eight in [false, true] {
                                let want = reference(&marker, &mask, width, height, eight);
                                let mut got = vec![0u8; width * height];
                                let (mask, marker) = (&mask[..], &marker[..]);
                                reconstruct(
                                    |y| marker.get(y * width..(y + 1) * width),
                                    |y| mask.get(y * width..(y + 1) * width),
                                    width,
                                    height,
                                    eight,
                                    &mut got,
                                    &mut stack,
                                )
                                .expect("V");
                                assert_eq!(
                                    got, want,
                                    "width {width} height {height} eight {eight}"
                                );
                            }
                        }
                    }
                }
            },
        );
    }
}
