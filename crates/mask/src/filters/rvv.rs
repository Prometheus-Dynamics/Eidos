#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! RVV 1.0 kernels for the mask filters on riscv64 (opt-in `rvv` feature,
//! inline assembly in `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`). Written, untested on board.
//!
//! - Distance transforms: the L1 and chessboard raster passes (the vertical
//!   step as byte lanes, the horizontal `row[x] = min(row[x], row[x - 1] + 1)`
//!   scan as an in-register log-step prefix minimum with a carry between
//!   strips) and the binary first dimension of the L2 transforms (the same
//!   scans over the 0/255 row, then the capped square for the watershed
//!   seeds). The L2 column envelopes stay scalar; their transposes already
//!   run on the vector layer's RVV lanes.
//! - Flood fills and border clearing: the run extents (first and last
//!   non-matching byte by vector compares, `vfirst.m` and a masked index
//!   maximum) and the run fills.
//!
//! Every value is a byte compare, saturating add or minimum, so the outputs
//! are the scalar ones. Each wrapper returns `None` / `false` without V and
//! the scalar code runs.

use core::arch::asm;
use eidos_frame::rvv::available;

/// The longest strip of the prefix scans: element indices stay below 256 at
/// SEW 8 (`vid.v` and the gather indices), at every VLEN.
const SCAN_STRIP: usize = 128;

/// The byte range a run predicate accepts: `(lo, hi)`, inclusive.
type Range = (u8, u8);

/// The range of bytes whose nonzero state is `target_on`.
fn nonzero_range(target_on: bool) -> Range {
    if target_on { (1, 255) } else { (0, 0) }
}

// ---------------------------------------------------------------- distances

/// The binary first dimension of the L1-capped distance (the scalar
/// `horizontal_binary_distance_row_u8`): `out[x]` is the distance from `x` to
/// the nearest zero of `src[..width]`, capped at 255. Returns whether the row
/// has a zero; `None` without V.
pub(crate) fn binary_distance_row(src: &[u8], width: usize, out: &mut [u8]) -> Option<bool> {
    // The scalar row fills all of `out` on a constant row: take only rows
    // the width of `out`, as every caller passes.
    if !available() || out.len() != width || src.len() < width {
        return None;
    }
    let (src, out) = (&src[..width], &mut out[..width]);
    if width == 0 {
        return Some(false);
    }
    // SAFETY: V is present; both rows hold `width` bytes.
    unsafe {
        let zeros = binarize_loop(src.as_ptr(), out.as_mut_ptr(), width);
        scan_forward_loop(out.as_mut_ptr(), width, 255);
        scan_backward_loop(out.as_mut_ptr(), width, 255);
        Some(zeros != 0)
    }
}

/// The capped squared first dimension of the watershed seeds (the scalar
/// `horizontal_binary_squared_distance_row_capped_u8`): `min(d * d, cap)` of
/// the distance to the nearest zero, with `d` capped at `cap`.
pub(crate) fn squared_distance_row(
    src: &[u8],
    width: usize,
    out: &mut [u8],
    cap: u8,
) -> Option<bool> {
    // The scalar row writes only `out[..width]`.
    let background = binary_distance_row(src, width, out.get_mut(..width)?)?;
    if width != 0 {
        // SAFETY: V is present (`binary_distance_row` returned).
        unsafe { square_cap_loop(out.as_mut_ptr(), width, cap) };
    }
    Some(background)
}

/// One raster pass of the u8 L1 transform over `width * height` distances:
/// forward (top-left to bottom-right) or backward. `false` without V.
pub(crate) fn l1_pass(distances: &mut [u8], width: usize, height: usize, forward: bool) -> bool {
    raster_pass(distances, width, height, forward, false)
}

/// One raster pass of the u8 chessboard transform. `false` without V.
pub(crate) fn chessboard_pass(
    distances: &mut [u8],
    width: usize,
    height: usize,
    forward: bool,
) -> bool {
    raster_pass(distances, width, height, forward, true)
}

fn raster_pass(
    distances: &mut [u8],
    width: usize,
    height: usize,
    forward: bool,
    chessboard: bool,
) -> bool {
    if !available() {
        return false;
    }
    if width == 0 || height == 0 {
        return true;
    }
    let distances = &mut distances[..width * height];
    let base = distances.as_mut_ptr();
    // SAFETY: V is present; every row pointer below addresses `width` bytes
    // inside `distances`, and the two rows of a step never overlap.
    unsafe {
        let rows: &mut dyn Iterator<Item = usize> = if forward {
            &mut (0..height)
        } else {
            &mut (0..height).rev()
        };
        let mut previous: Option<*const u8> = None;
        for y in rows {
            let row = base.add(y * width);
            if let Some(other) = previous {
                if chessboard {
                    min_three_neighbor_row(row, other, width);
                } else {
                    min_increment_loop(row, other, width);
                }
            }
            if forward {
                scan_forward_loop(row, width, 255);
            } else {
                scan_backward_loop(row, width, 255);
            }
            previous = Some(row);
        }
    }
    true
}

/// `row[x] = min(row[x], min(other[x - 1..=x + 1]) + 1)`, clamped at the edges
/// (the scalar `min_with_three_neighbor_row_u8`).
///
/// # Safety
/// V is present; `row` and `other` address `width` bytes each.
unsafe fn min_three_neighbor_row(row: *mut u8, other: *const u8, width: usize) {
    let inc = |value: u8| value.saturating_add(1);
    if width == 1 {
        *row = (*row).min(inc(*other));
        return;
    }
    *row = (*row).min(inc((*other).min(*other.add(1))));
    if width > 2 {
        min_three_loop(row.add(1), other, width - 2);
    }
    let last = width - 1;
    *row.add(last) = (*row.add(last)).min(inc((*other.add(last - 1)).min(*other.add(last))));
}

// ---------------------------------------------------------------- runs

/// The RVV form of the in-place `fill_run_in_place`: fills with `fill_value`
/// the run of bytes whose nonzero state is `target_on` around the fillable
/// `x`, and returns its half-open extent.
pub(crate) fn fill_run(
    row: &mut [u8],
    x: usize,
    target_on: bool,
    fill_value: u8,
) -> Option<(usize, usize)> {
    if !available() {
        return None;
    }
    let range = nonzero_range(target_on);
    let n = row.len();
    let p = row.as_mut_ptr();
    // SAFETY: V is present; every pointer and length stays inside `row`.
    unsafe {
        let start = (last_mismatch_loop(p, core::ptr::null(), x, range) + 1) as usize;
        let end = x + first_mismatch_loop(p.add(x), core::ptr::null(), n - x, range);
        fill_loop(p.add(start), end - start, fill_value);
        Some((start, end))
    }
}

/// The RVV form of `mark_run_around`: marks 255 in `dst` the run of unmarked
/// pixels around `x` whose `src` nonzero state is `target_on`.
pub(crate) fn mark_run_around(
    src: &[u8],
    dst: &mut [u8],
    x: usize,
    target_on: bool,
) -> Option<(usize, usize)> {
    if !available() {
        return None;
    }
    let range = nonzero_range(target_on);
    let n = src.len().min(dst.len());
    // SAFETY: V is present; every pointer and length stays inside both rows.
    unsafe {
        let start = (last_mismatch_loop(src.as_ptr(), dst.as_ptr(), x, range) + 1) as usize;
        let end = x + first_mismatch_loop(src.as_ptr().add(x), dst.as_ptr().add(x), n - x, range);
        fill_loop(dst.as_mut_ptr().add(start), end - start, 255);
        Some((start, end))
    }
}

/// The RVV form of `mark_matching_forward`: marks from `x` up to the first
/// pixel before `end` that is marked or does not match; returns that column.
pub(crate) fn mark_forward(
    src: &[u8],
    dst: &mut [u8],
    x: usize,
    end: usize,
    target_on: bool,
) -> Option<usize> {
    if !available() {
        return None;
    }
    if x >= end {
        return Some(x);
    }
    let range = nonzero_range(target_on);
    // SAFETY: V is present; `x..end` lies inside both rows.
    unsafe {
        let stop =
            x + first_mismatch_loop(src.as_ptr().add(x), dst.as_ptr().add(x), end - x, range);
        fill_loop(dst.as_mut_ptr().add(x), stop - x, 255);
        Some(stop)
    }
}

/// The RVV form of the seeded in-place flood's run growth: from the filled
/// run `left..=right` of `row`, fills with `fill_value` the matching pixels
/// to the left down to `x_min` and to the right below `x_end`; returns the
/// new `(left, right)` and how many it filled.
pub(crate) fn extend_in_place(
    row: &mut [u8],
    left: usize,
    right: usize,
    x_min: usize,
    x_end: usize,
    target_on: bool,
    fill_value: u8,
) -> Option<(usize, usize, u32)> {
    if !available() || x_end > row.len() || left < x_min || right >= x_end {
        return None;
    }
    let range = nonzero_range(target_on);
    let p = row.as_mut_ptr();
    // SAFETY: V is present; `x_min <= left <= right < x_end <= row.len()`.
    unsafe {
        let start = x_min
            + (last_mismatch_loop(p.add(x_min), core::ptr::null(), left - x_min, range) + 1)
                as usize;
        let end = right
            + 1
            + first_mismatch_loop(
                p.add(right + 1),
                core::ptr::null(),
                x_end - right - 1,
                range,
            );
        fill_loop(p.add(start), left - start, fill_value);
        fill_loop(p.add(right + 1), end - right - 1, fill_value);
        Some((start, end - 1, ((left - start) + (end - right - 1)) as u32))
    }
}

/// The RVV form of `enqueue_mask_neighbor_runs_in_place` on one row: fills
/// every matching run inside `left..=right` and queues it as
/// `(y * width + start, end x)`; returns how many pixels it filled.
pub(crate) fn neighbor_runs_in_place(
    row: &mut [u8],
    y: usize,
    width: usize,
    queue: &mut alloc::vec::Vec<u32>,
    left: usize,
    right: usize,
    target_on: bool,
    fill_value: u8,
) -> Option<u32> {
    if !available() || right >= row.len() {
        return None;
    }
    let (matching, other) = (nonzero_range(target_on), nonzero_range(!target_on));
    let p = row.as_mut_ptr();
    let end = right + 1;
    let mut filled = 0u32;
    let mut x = left;
    while x < end {
        // SAFETY: V is present; `x < end <= row.len()`.
        unsafe {
            x += first_mismatch_loop(p.add(x), core::ptr::null(), end - x, other);
            if x >= end {
                break;
            }
            let stop = x + first_mismatch_loop(p.add(x), core::ptr::null(), end - x, matching);
            fill_loop(p.add(x), stop - x, fill_value);
            queue.push((y * width + x) as u32);
            queue.push((stop - 1) as u32);
            filled = filled.saturating_add((stop - x) as u32);
            x = stop;
        }
    }
    Some(filled)
}

/// The RVV form of the luma flood's run growth on a native luma row: from
/// the run `left..=right`, walks left and right over pixels that are marked
/// in `dst` or whose luma is within `tolerance` of `seed`, marking the
/// unmarked ones 255; returns the new `(left, right)` and how many it marked.
pub(crate) fn luma_span(
    src: &[u8],
    dst: &mut [u8],
    left: usize,
    right: usize,
    width: usize,
    seed: u8,
    tolerance: u8,
) -> Option<(usize, usize, u32)> {
    if !available() || src.len() < width || dst.len() < width || right >= width || left > right {
        return None;
    }
    let range = (
        seed.saturating_sub(tolerance),
        seed.saturating_add(tolerance),
    );
    let (a, b) = (src.as_ptr(), dst.as_mut_ptr());
    // SAFETY: V is present; `left <= right < width <= len` of both rows.
    unsafe {
        let start = (last_fail_loop(a, b, left, range, true) + 1) as usize;
        let end = right
            + 1
            + first_fail_loop(
                a.add(right + 1),
                b.add(right + 1),
                width - right - 1,
                range,
                true,
            );
        let marked = mark_zeros_loop(b.add(start), left - start)
            + mark_zeros_loop(b.add(right + 1), end - right - 1);
        Some((start, end - 1, marked as u32))
    }
}

/// The first and last nonzero bytes of `row` (`None` if it has none);
/// `None` outside without V.
pub(crate) fn nonzero_extent(row: &[u8]) -> Option<Option<(usize, usize)>> {
    if !available() {
        return None;
    }
    let zero = nonzero_range(false);
    // SAFETY: V is present; the loops read `row` only.
    unsafe {
        let first = first_mismatch_loop(row.as_ptr(), core::ptr::null(), row.len(), zero);
        if first >= row.len() {
            return Some(None);
        }
        let last = last_mismatch_loop(row.as_ptr(), core::ptr::null(), row.len(), zero) as usize;
        Some(Some((first, last)))
    }
}

// ---------------------------------------------------------------- asm

/// `dst[x] = 0` where `src[x] == 0`, else 255; returns the number of zeros.
#[inline(never)]
unsafe fn binarize_loop(src: *const u8, dst: *mut u8, n: usize) -> usize {
    let zeros: usize;
    asm!(
        ".option push",
        ".option arch, +v",
        "mv {z}, zero",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vle8.v v8, ({src})",
        "vmseq.vi v0, v8, 0",
        "vcpop.m {t}, v0",
        "add {z}, {z}, {t}",
        "vmv.v.i v16, -1",
        "vmerge.vim v16, v16, 0, v0",
        "vse8.v v16, ({dst})",
        "add {src}, {src}, {vl}",
        "add {dst}, {dst}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        z = out(reg) zeros,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        options(nostack),
    );
    zeros
}

/// In place, left to right: `p[x] = min(p[x], p[x - 1] + 1)` (saturating),
/// with `p[-1] = carry`. Each strip of at most [`SCAN_STRIP`] bytes is a
/// log-step prefix minimum (`v = min(v, slideup(v, s) + s)` for s = 1, 2,
/// 4, ...), then `min(v[i], carry + i + 1)` brings in the previous strip's
/// last value. `n` > 0.
#[inline(never)]
unsafe fn scan_forward_loop(p: *mut u8, n: usize, carry: u8) {
    asm!(
        ".option push",
        ".option arch, +v",
        "1:",
        "mv {avl}, {n}",
        "bleu {n}, {cap}, 2f",
        "mv {avl}, {cap}",
        "2:",
        "vsetvli {vl}, {avl}, e8, m8, ta, ma",
        "vle8.v v8, ({p})",
        "li {s}, 1",
        "3:",
        "bgeu {s}, {vl}, 4f",
        "vmv.v.i v16, -1",
        "vslideup.vx v16, v8, {s}",
        "vsaddu.vx v16, v16, {s}",
        "vminu.vv v8, v8, v16",
        "slli {s}, {s}, 1",
        "j 3b",
        "4:",
        "vid.v v16",
        "vadd.vi v16, v16, 1",
        "vsaddu.vx v16, v16, {c}",
        "vminu.vv v8, v8, v16",
        "vse8.v v8, ({p})",
        "addi {t}, {vl}, -1",
        "vslidedown.vx v16, v8, {t}",
        "vmv.x.s {c}, v16",
        "andi {c}, {c}, 255",
        "add {p}, {p}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 1b",
        ".option pop",
        avl = out(reg) _,
        vl = out(reg) _,
        s = out(reg) _,
        t = out(reg) _,
        cap = in(reg) SCAN_STRIP,
        c = inout(reg) usize::from(carry) => _,
        n = inout(reg) n => _,
        p = inout(reg) p => _,
        options(nostack),
    );
}

/// In place, right to left: `p[x] = min(p[x], p[x + 1] + 1)` (saturating),
/// with `p[n] = carry`. Strips run from the end; each is reversed with
/// `vrgather`, scanned as in [`scan_forward_loop`] and reversed back. `n` > 0.
#[inline(never)]
unsafe fn scan_backward_loop(p: *mut u8, n: usize, carry: u8) {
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
        "add {q}, {p}, {n}",
        "vle8.v v8, ({q})",
        "vid.v v24",
        "addi {t}, {vl}, -1",
        "vrsub.vx v24, v24, {t}",
        "vrgather.vv v16, v8, v24",
        "li {s}, 1",
        "3:",
        "bgeu {s}, {vl}, 4f",
        "vmv.v.i v0, -1",
        "vslideup.vx v0, v16, {s}",
        "vsaddu.vx v0, v0, {s}",
        "vminu.vv v16, v16, v0",
        "slli {s}, {s}, 1",
        "j 3b",
        "4:",
        "vid.v v0",
        "vadd.vi v0, v0, 1",
        "vsaddu.vx v0, v0, {c}",
        "vminu.vv v16, v16, v0",
        "vslidedown.vx v0, v16, {t}",
        "vmv.x.s {c}, v0",
        "andi {c}, {c}, 255",
        "vrgather.vv v8, v16, v24",
        "vse8.v v8, ({q})",
        "bnez {n}, 1b",
        ".option pop",
        avl = out(reg) _,
        vl = out(reg) _,
        s = out(reg) _,
        t = out(reg) _,
        q = out(reg) _,
        cap = in(reg) SCAN_STRIP,
        c = inout(reg) usize::from(carry) => _,
        n = inout(reg) n => _,
        p = in(reg) p,
        options(nostack),
    );
}

/// `row[x] = min(row[x], other[x] + 1)` (saturating). `n` > 0.
#[inline(never)]
unsafe fn min_increment_loop(row: *mut u8, other: *const u8, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vle8.v v8, ({row})",
        "vle8.v v16, ({other})",
        "vsaddu.vi v16, v16, 1",
        "vminu.vv v8, v8, v16",
        "vse8.v v8, ({row})",
        "add {row}, {row}, {vl}",
        "add {other}, {other}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        n = inout(reg) n => _,
        row = inout(reg) row => _,
        other = inout(reg) other => _,
        options(nostack),
    );
}

/// `row[x] = min(row[x], min(other[x], other[x + 1], other[x + 2]) + 1)`
/// (saturating): `row` is the interior from column 1, `other` the
/// neighbour row from column 0. `n` > 0.
#[inline(never)]
unsafe fn min_three_loop(row: *mut u8, other: *const u8, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vle8.v v8, ({other})",
        "addi {t}, {other}, 1",
        "vle8.v v16, ({t})",
        "vminu.vv v8, v8, v16",
        "addi {t}, {other}, 2",
        "vle8.v v16, ({t})",
        "vminu.vv v8, v8, v16",
        "vsaddu.vi v8, v8, 1",
        "vle8.v v16, ({row})",
        "vminu.vv v16, v16, v8",
        "vse8.v v16, ({row})",
        "add {row}, {row}, {vl}",
        "add {other}, {other}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        row = inout(reg) row => _,
        other = inout(reg) other => _,
        options(nostack),
    );
}

/// In place: `p[x] = min(p[x] * p[x], cap)` (16-bit products). `n` > 0.
#[inline(never)]
unsafe fn square_cap_loop(p: *mut u8, n: usize, cap: u8) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m4, ta, ma",
        "vle8.v v8, ({p})",
        "vwmulu.vv v16, v8, v8",
        "vsetvli zero, {vl}, e16, m8, ta, ma",
        "vminu.vx v16, v16, {cap}",
        "vsetvli zero, {vl}, e8, m4, ta, ma",
        "vnsrl.wi v8, v16, 0",
        "vse8.v v8, ({p})",
        "add {p}, {p}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        n = inout(reg) n => _,
        p = inout(reg) p => _,
        cap = in(reg) usize::from(cap),
        options(nostack),
    );
}

/// The first `i < n` where `a[i]` is outside `range` or (with `b` non-null)
/// `b[i] != 0`; `n` if none.
unsafe fn first_mismatch_loop(a: *const u8, b: *const u8, n: usize, range: Range) -> usize {
    first_fail_loop(a, b, n, range, false)
}

/// The last `i < n` where `a[i]` is outside `range` or (with `b` non-null)
/// `b[i] != 0`; -1 if none.
unsafe fn last_mismatch_loop(a: *const u8, b: *const u8, n: usize, range: Range) -> isize {
    last_fail_loop(a, b, n, range, false)
}

/// The first `i < n` that fails: `a[i]` outside `range`, and then with `b`
/// non-null either `b[i] != 0` also fails (`marked_pass` false) or
/// `b[i] != 0` passes (`marked_pass` true). `n` if none.
#[inline(never)]
unsafe fn first_fail_loop(
    a: *const u8,
    b: *const u8,
    n: usize,
    range: Range,
    marked_pass: bool,
) -> usize {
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
        "vmsltu.vx v0, v8, {lo}",
        "vmsgtu.vx v1, v8, {hi}",
        "vmor.mm v0, v0, v1",
        "beqz {b}, 2f",
        "vle8.v v16, ({b})",
        "vmsne.vi v1, v16, 0",
        "add {b}, {b}, {vl}",
        "bnez {mp}, 6f",
        "vmor.mm v0, v0, v1",
        "j 2f",
        "6:",
        "vmandn.mm v0, v0, v1",
        "2:",
        "vfirst.m {at}, v0",
        "bgez {at}, 3f",
        "add {a}, {a}, {vl}",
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
        done = out(reg) done,
        rest = inout(reg) n => _,
        a = inout(reg) a => _,
        b = inout(reg) b => _,
        lo = in(reg) usize::from(range.0),
        hi = in(reg) usize::from(range.1),
        mp = in(reg) usize::from(marked_pass),
        options(nostack),
    );
    done
}

/// The last `i < n` that fails (as in [`first_fail_loop`]); -1 if none.
/// Strips of at most [`SCAN_STRIP`] from the end, the index found as the
/// masked maximum of `vid`.
#[inline(never)]
unsafe fn last_fail_loop(
    a: *const u8,
    b: *const u8,
    n: usize,
    range: Range,
    marked_pass: bool,
) -> isize {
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
        "add {t}, {a}, {n}",
        "vle8.v v8, ({t})",
        "vmsltu.vx v0, v8, {lo}",
        "vmsgtu.vx v1, v8, {hi}",
        "vmor.mm v0, v0, v1",
        "beqz {b}, 3f",
        "add {t}, {b}, {n}",
        "vle8.v v16, ({t})",
        "vmsne.vi v1, v16, 0",
        "bnez {mp}, 6f",
        "vmor.mm v0, v0, v1",
        "j 3f",
        "6:",
        "vmandn.mm v0, v0, v1",
        "3:",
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
        cap = in(reg) SCAN_STRIP,
        n = inout(reg) n => _,
        a = in(reg) a,
        b = in(reg) b,
        lo = in(reg) usize::from(range.0),
        hi = in(reg) usize::from(range.1),
        mp = in(reg) usize::from(marked_pass),
        options(nostack),
    );
    found
}

/// Sets 255 every zero byte of `p[..n]`; returns how many it set.
#[inline(never)]
unsafe fn mark_zeros_loop(p: *mut u8, n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let count: usize;
    asm!(
        ".option push",
        ".option arch, +v",
        "mv {c}, zero",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vle8.v v8, ({p})",
        "vmseq.vi v0, v8, 0",
        "vcpop.m {t}, v0",
        "add {c}, {c}, {t}",
        "vmerge.vim v8, v8, -1, v0",
        "vse8.v v8, ({p})",
        "add {p}, {p}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        c = out(reg) count,
        n = inout(reg) n => _,
        p = inout(reg) p => _,
        options(nostack),
    );
    count
}

/// `p[..n] = value`.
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
    use std::vec::Vec;

    /// The scalar references, copied from `filters::baseline` (whose
    /// functions take these kernels in an `rvv` build).
    mod scalar {
        pub(super) fn horizontal_binary_distance_row_scalar(
            src: &[u8],
            width: usize,
            out: &mut [u8],
        ) -> bool {
            let src = &src[..width];
            if src.iter().all(|&pixel| pixel != 0) {
                out.fill(255);
                return false;
            }
            if src.iter().all(|&pixel| pixel == 0) {
                out.fill(0);
                return true;
            }
            let mut has_background = false;
            let mut distance = 255u16;
            for x in 0..width {
                if src[x] == 0 {
                    distance = 0;
                    has_background = true;
                } else if distance < 255 {
                    distance += 1;
                }
                out[x] = distance as u8;
            }
            distance = 255;
            for x in (0..width).rev() {
                if src[x] == 0 {
                    distance = 0;
                } else if distance < 255 {
                    distance += 1;
                }
                out[x] = out[x].min(distance as u8);
            }
            has_background
        }

        fn capped_square_u8(distance: u16, cap: u8) -> u8 {
            distance.saturating_mul(distance).min(u16::from(cap)) as u8
        }

        pub(super) fn horizontal_binary_squared_distance_row_capped_scalar(
            src: &[u8],
            width: usize,
            out: &mut [u8],
            cap: u8,
        ) -> bool {
            let src = &src[..width];
            if src.iter().all(|&pixel| pixel != 0) {
                out[..width].fill(cap);
                return false;
            }
            if src.iter().all(|&pixel| pixel == 0) {
                out[..width].fill(0);
                return true;
            }
            let mut has_background = false;
            let mut distance = u16::from(cap);
            for x in 0..width {
                if src[x] == 0 {
                    distance = 0;
                    has_background = true;
                } else if distance < u16::from(cap) {
                    distance += 1;
                }
                out[x] = capped_square_u8(distance, cap);
            }
            distance = u16::from(cap);
            for x in (0..width).rev() {
                if src[x] == 0 {
                    distance = 0;
                } else if distance < u16::from(cap) {
                    distance += 1;
                }
                out[x] = out[x].min(capped_square_u8(distance, cap));
            }
            has_background
        }

        fn scan_left_to_right_u8(row: &mut [u8]) {
            for x in 1..row.len() {
                row[x] = row[x].min(row[x - 1].saturating_add(1));
            }
        }

        fn scan_right_to_left_u8(row: &mut [u8]) {
            for x in (0..row.len().saturating_sub(1)).rev() {
                row[x] = row[x].min(row[x + 1].saturating_add(1));
            }
        }

        fn min_with_three_neighbor_row_u8(row: &mut [u8], other: &[u8]) {
            let width = row.len();
            for x in 0..width {
                let lo = x.saturating_sub(1);
                let hi = (x + 1).min(width - 1);
                let m = other[lo..=hi].iter().copied().min().expect("window");
                row[x] = row[x].min(m.saturating_add(1));
            }
        }

        fn pass(d: &mut [u8], width: usize, height: usize, forward: bool, chessboard: bool) {
            if width == 0 || height == 0 {
                return;
            }
            let order: std::vec::Vec<usize> = if forward {
                (0..height).collect()
            } else {
                (0..height).rev().collect()
            };
            for (i, &y) in order.iter().enumerate() {
                if i > 0 {
                    let other: std::vec::Vec<u8> = d[order[i - 1] * width..][..width].to_vec();
                    let row = &mut d[y * width..][..width];
                    if chessboard {
                        min_with_three_neighbor_row_u8(row, &other);
                    } else {
                        for (v, &o) in row.iter_mut().zip(&other) {
                            *v = (*v).min(o.saturating_add(1));
                        }
                    }
                }
                let row = &mut d[y * width..][..width];
                if forward {
                    scan_left_to_right_u8(row)
                } else {
                    scan_right_to_left_u8(row)
                }
            }
        }

        pub(super) fn l1_forward_pass_u8_scalar(d: &mut [u8], w: usize, h: usize) {
            pass(d, w, h, true, false);
        }
        pub(super) fn l1_backward_pass_u8_scalar(d: &mut [u8], w: usize, h: usize) {
            pass(d, w, h, false, false);
        }
        pub(super) fn chessboard_forward_pass_u8_scalar(d: &mut [u8], w: usize, h: usize) {
            pass(d, w, h, true, true);
        }
        pub(super) fn chessboard_backward_pass_u8_scalar(d: &mut [u8], w: usize, h: usize) {
            pass(d, w, h, false, true);
        }

        pub(super) fn fill_run_in_place_scalar(
            row: &mut [u8],
            x: usize,
            target_on: bool,
            fill_value: u8,
        ) -> (usize, usize) {
            let fillable = |value: u8| (value != 0) == target_on;
            let mut start = x;
            while start > 0 && fillable(row[start - 1]) {
                start -= 1;
                row[start] = fill_value;
            }
            let mut end = x;
            while end < row.len() && fillable(row[end]) {
                row[end] = fill_value;
                end += 1;
            }
            (start, end)
        }

        pub(super) fn mark_run_around_scalar(
            src: &[u8],
            dst: &mut [u8],
            x: usize,
            target_on: bool,
        ) -> (usize, usize) {
            let mut start = x;
            while start > 0 && dst[start - 1] == 0 && (src[start - 1] != 0) == target_on {
                start -= 1;
                dst[start] = 255;
            }
            let end = mark_matching_forward_scalar(src, dst, x, src.len(), target_on);
            (start, end)
        }

        pub(super) fn mark_matching_forward_scalar(
            src: &[u8],
            dst: &mut [u8],
            mut x: usize,
            end: usize,
            target_on: bool,
        ) -> usize {
            while x < end && dst[x] == 0 && (src[x] != 0) == target_on {
                dst[x] = 255;
                x += 1;
            }
            x
        }
    }

    fn bytes(seed: u64, n: usize, density: u64) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                match density {
                    0 => 0,
                    1 => 255,
                    _ if state % 16 < density => state as u8 | 1,
                    _ => 0,
                }
            })
            .collect()
    }

    /// Every width up to 70, odd sizes and lengths around the strips at VLEN
    /// 128 to 512.
    fn widths() -> impl Iterator<Item = usize> {
        (0..=70).chain([95, 127, 128, 129, 255, 256, 257, 511, 513, 1283])
    }

    /// The lane says whether V is present (`RVV_EXPECT_V`, set by the qemu
    /// lanes), so the kernel tests below cannot pass by skipping.
    #[test]
    fn lane_v_state_is_the_expected_one() {
        let Ok(expect) = std::env::var("RVV_EXPECT_V") else {
            return;
        };
        assert_eq!(available(), expect == "1");
    }

    fn check_distance_rows() {
        if !available() {
            return;
        }
        for width in widths() {
            for density in 0..16 {
                let src = bytes(width as u64 * 31 + density, width + 3, density);
                let mut want = std::vec![7u8; width];
                let want_bg = scalar::horizontal_binary_distance_row_scalar(&src, width, &mut want);
                let mut got = std::vec![7u8; width];
                let got_bg = binary_distance_row(&src, width, &mut got).expect("V");
                assert_eq!(
                    (got_bg, &got),
                    (want_bg, &want),
                    "binary width {width} density {density}"
                );
                for cap in [0u8, 1, 3, 17, 64, 200, 255] {
                    let mut want = std::vec![9u8; width + 1];
                    let want_bg = scalar::horizontal_binary_squared_distance_row_capped_scalar(
                        &src, width, &mut want, cap,
                    );
                    let mut got = std::vec![9u8; width + 1];
                    let got_bg = squared_distance_row(&src, width, &mut got, cap).expect("V");
                    assert_eq!(
                        (got_bg, &got),
                        (want_bg, &want),
                        "squared width {width} cap {cap}"
                    );
                }
            }
        }
    }

    fn check_raster_passes() {
        if !available() {
            return;
        }
        for width in widths().filter(|&w| w <= 300) {
            for height in [1usize, 2, 3, 7] {
                for density in [2u64, 8, 14] {
                    let mut grid = bytes(
                        width as u64 * 7 + height as u64 + density,
                        width * height,
                        density,
                    );
                    for v in &mut grid {
                        *v = if *v == 0 { 0 } else { 255 };
                    }
                    for chessboard in [false, true] {
                        let mut want = grid.clone();
                        let mut got = grid.clone();
                        if chessboard {
                            scalar::chessboard_forward_pass_u8_scalar(&mut want, width, height);
                            scalar::chessboard_backward_pass_u8_scalar(&mut want, width, height);
                            assert!(chessboard_pass(&mut got, width, height, true));
                            assert!(chessboard_pass(&mut got, width, height, false));
                        } else {
                            scalar::l1_forward_pass_u8_scalar(&mut want, width, height);
                            scalar::l1_backward_pass_u8_scalar(&mut want, width, height);
                            assert!(l1_pass(&mut got, width, height, true));
                            assert!(l1_pass(&mut got, width, height, false));
                        }
                        assert_eq!(
                            got, want,
                            "width {width} height {height} chessboard {chessboard}"
                        );
                    }
                }
            }
        }
    }

    fn check_runs() {
        if !available() {
            return;
        }
        for width in widths() {
            if width == 0 {
                continue;
            }
            for density in [1u64, 3, 8, 13, 15] {
                let src = bytes(width as u64 * 13 + density, width, density);
                let marks = bytes(width as u64 * 5 + 1, width, 2);
                for target_on in [false, true] {
                    for x in 0..width {
                        if (src[x] != 0) == target_on {
                            let fill_value = if target_on { 0 } else { 255 };
                            let mut want = src.clone();
                            let want_span = scalar::fill_run_in_place_scalar(
                                &mut want, x, target_on, fill_value,
                            );
                            let mut got = src.clone();
                            let got_span = fill_run(&mut got, x, target_on, fill_value).expect("V");
                            assert_eq!(
                                (got_span, &got),
                                (want_span, &want),
                                "fill width {width} x {x}"
                            );
                            if marks[x] == 0 {
                                let mut want = marks.clone();
                                let want_span =
                                    scalar::mark_run_around_scalar(&src, &mut want, x, target_on);
                                let mut got = marks.clone();
                                let got_span =
                                    mark_run_around(&src, &mut got, x, target_on).expect("V");
                                assert_eq!(
                                    (got_span, &got),
                                    (want_span, &want),
                                    "mark width {width} x {x}"
                                );
                            }
                        }
                        let end = (x + 1 + (x * 7) % 40).min(width);
                        let mut want = marks.clone();
                        let want_stop = scalar::mark_matching_forward_scalar(
                            &src, &mut want, x, end, target_on,
                        );
                        let mut got = marks.clone();
                        let got_stop = mark_forward(&src, &mut got, x, end, target_on).expect("V");
                        assert_eq!(
                            (got_stop, &got),
                            (want_stop, &want),
                            "forward width {width} x {x}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn rvv_distance_rows_match_scalar() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.mask.distance_transform_l2",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.mask.distance_transform_signed_l2_bias128",
                    daedalus_accel::Backend::Rvv,
                ),
                ("eidos.mask.prepare_watershed", daedalus_accel::Backend::Rvv),
            ],
            check_distance_rows,
        );
    }

    #[test]
    fn rvv_distance_passes_match_scalar() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.mask.distance_transform",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.mask.distance_transform_cityblock",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.mask.distance_transform_chessboard",
                    daedalus_accel::Backend::Rvv,
                ),
            ],
            check_raster_passes,
        );
    }

    #[test]
    fn rvv_flood_runs_match_scalar() {
        crate::accel::conform(
            "eidos.mask.clear_border",
            daedalus_accel::Backend::Rvv,
            check_runs,
        );
    }

    /// The seeded in-place flood's run growth and neighbour-run fill, against
    /// the `seeded_flood_fill_roi` / `enqueue_mask_neighbor_runs_in_place`
    /// byte loops.
    fn check_in_place_spans() {
        if !available() {
            return;
        }
        for width in widths().filter(|&w| w > 0) {
            for density in [1u64, 4, 9, 14] {
                let src = bytes(width as u64 * 17 + density, width, density);
                for target_on in [false, true] {
                    let fill_value = if target_on { 0 } else { 255 };
                    let fillable = |v: u8| (v != 0) == target_on;
                    for x in 0..width {
                        let x_min = x / 3;
                        let x_end = width - (width - x - 1) / 4;
                        let right = (x + (x % 3)).min(x_end - 1);
                        let mut want = src.clone();
                        let (mut left, mut r, mut filled) = (x, right, 0u32);
                        while left > x_min && fillable(want[left - 1]) {
                            want[left - 1] = fill_value;
                            left -= 1;
                            filled += 1;
                        }
                        while r + 1 < x_end && fillable(want[r + 1]) {
                            want[r + 1] = fill_value;
                            r += 1;
                            filled += 1;
                        }
                        let mut got = src.clone();
                        let span = extend_in_place(
                            &mut got, x, right, x_min, x_end, target_on, fill_value,
                        )
                        .expect("V");
                        assert_eq!(
                            (span, &got),
                            ((left, r, filled), &want),
                            "extend width {width} x {x}"
                        );

                        let mut want = src.clone();
                        let mut want_queue = std::vec![9u32];
                        let mut want_filled = 0u32;
                        let mut xx = x;
                        while xx <= right {
                            if fillable(want[xx]) {
                                want_queue.push((3 * width + xx) as u32);
                                while xx <= right && fillable(want[xx]) {
                                    want[xx] = fill_value;
                                    want_filled += 1;
                                    xx += 1;
                                }
                                want_queue.push((xx - 1) as u32);
                            } else {
                                xx += 1;
                            }
                        }
                        let mut got = src.clone();
                        let mut got_queue = std::vec![9u32];
                        let got_filled = neighbor_runs_in_place(
                            &mut got,
                            3,
                            width,
                            &mut got_queue,
                            x,
                            right,
                            target_on,
                            fill_value,
                        )
                        .expect("V");
                        assert_eq!(
                            (got_filled, &got_queue, &got),
                            (want_filled, &want_queue, &want),
                            "neighbor runs width {width} x {x}"
                        );
                    }
                }
            }
        }
    }

    /// The luma flood's run growth against the `flood_luma_region_to_output`
    /// byte loops, and the row extents of the small-hole bounds.
    fn check_luma_spans_and_extents() {
        if !available() {
            return;
        }
        for width in widths().filter(|&w| w > 0) {
            let luma = bytes(width as u64 * 3 + 11, width, 16);
            let marks = bytes(width as u64 * 29 + 5, width, 3);
            for (seed, tolerance) in [(0u8, 0u8), (128, 40), (250, 9), (3, 255), (77, 0)] {
                let matches = |v: u8| v.abs_diff(seed) <= tolerance;
                for x in 0..width {
                    let right = (x + x % 4).min(width - 1);
                    let mut want = marks.clone();
                    let (mut left, mut r, mut filled) = (x, right, 0u32);
                    while left > 0 {
                        let next = left - 1;
                        if want[next] != 0 {
                            left = next;
                        } else if matches(luma[next]) {
                            want[next] = 255;
                            filled += 1;
                            left = next;
                        } else {
                            break;
                        }
                    }
                    while r + 1 < width {
                        let next = r + 1;
                        if want[next] != 0 {
                            r = next;
                        } else if matches(luma[next]) {
                            want[next] = 255;
                            filled += 1;
                            r = next;
                        } else {
                            break;
                        }
                    }
                    let mut got = marks.clone();
                    let span =
                        luma_span(&luma, &mut got, x, right, width, seed, tolerance).expect("V");
                    assert_eq!(
                        (span, &got),
                        ((left, r, filled), &want),
                        "luma width {width} x {x} seed {seed}"
                    );
                }
            }
            for density in [0u64, 1, 2, 9] {
                let row = bytes(width as u64 + density * 1000, width, density);
                let first = row.iter().position(|&v| v != 0);
                let want = first.map(|f| (f, row.iter().rposition(|&v| v != 0).expect("nonzero")));
                assert_eq!(
                    nonzero_extent(&row).expect("V"),
                    want,
                    "extent width {width}"
                );
            }
        }
    }

    #[test]
    fn rvv_flood_spans_match_scalar() {
        crate::accel::conform_all(
            &[
                ("eidos.mask.flood_fill_seeded", daedalus_accel::Backend::Rvv),
                (
                    "eidos.mask.flood_fill_luma_tolerance",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.mask.remove_small_holes",
                    daedalus_accel::Backend::Rvv,
                ),
            ],
            || {
                check_in_place_spans();
                check_luma_spans_and_extents();
            },
        );
    }
}
