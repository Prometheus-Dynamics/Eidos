#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! NEON kernels for the mask filters on aarch64, the forms of the RVV
//! module (`filters/rvv.rs`): distance transform raster passes and the L2
//! transforms' binary first dimension (the horizontal scan as an
//! in-register log-step prefix minimum with a carry between registers),
//! and the flood-fill and border-clear run extents. Every value is a byte
//! compare, saturating add or minimum, so the outputs are the scalar ones.
//! The L2 column envelopes stay scalar. Written, untested on board.

use core::arch::aarch64::*;

/// NEON is part of the AArch64 baseline.
#[inline(always)]
pub(crate) fn available() -> bool {
    true
}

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
/// has a zero; `None`.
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
    // SAFETY: both rows hold `width` bytes.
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
/// forward (top-left to bottom-right) or backward. `false`.
pub(crate) fn l1_pass(distances: &mut [u8], width: usize, height: usize, forward: bool) -> bool {
    raster_pass(distances, width, height, forward, false)
}

/// One raster pass of the u8 chessboard transform. `false`.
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
    // SAFETY: every row pointer below addresses `width` bytes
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
/// `row` and `other` address `width` bytes each.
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

/// The NEON form of the in-place `fill_run_in_place`: fills with `fill_value`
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
    // SAFETY: every pointer and length stays inside `row`.
    unsafe {
        let start = (last_mismatch_loop(p, core::ptr::null(), x, range) + 1) as usize;
        let end = x + first_mismatch_loop(p.add(x), core::ptr::null(), n - x, range);
        fill_loop(p.add(start), end - start, fill_value);
        Some((start, end))
    }
}

/// The NEON form of `mark_run_around`: marks 255 in `dst` the run of unmarked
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
    // SAFETY: every pointer and length stays inside both rows.
    unsafe {
        let start = (last_mismatch_loop(src.as_ptr(), dst.as_ptr(), x, range) + 1) as usize;
        let end = x + first_mismatch_loop(src.as_ptr().add(x), dst.as_ptr().add(x), n - x, range);
        fill_loop(dst.as_mut_ptr().add(start), end - start, 255);
        Some((start, end))
    }
}

/// The NEON form of `mark_matching_forward`: marks from `x` up to the first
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
    // SAFETY: `x..end` lies inside both rows.
    unsafe {
        let stop =
            x + first_mismatch_loop(src.as_ptr().add(x), dst.as_ptr().add(x), end - x, range);
        fill_loop(dst.as_mut_ptr().add(x), stop - x, 255);
        Some(stop)
    }
}

/// The NEON form of the seeded in-place flood's run growth: from the filled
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
    // SAFETY: `x_min <= left <= right < x_end <= row.len()`.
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

/// The NEON form of `enqueue_mask_neighbor_runs_in_place` on one row: fills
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
        // SAFETY: `x < end <= row.len()`.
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

/// The NEON form of the luma flood's run growth on a native luma row: from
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
    // SAFETY: `left <= right < width <= len` of both rows.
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
/// `None` outside.
pub(crate) fn nonzero_extent(row: &[u8]) -> Option<Option<(usize, usize)>> {
    if !available() {
        return None;
    }
    let zero = nonzero_range(false);
    // SAFETY: the loops read `row` only.
    unsafe {
        let first = first_mismatch_loop(row.as_ptr(), core::ptr::null(), row.len(), zero);
        if first >= row.len() {
            return Some(None);
        }
        let last = last_mismatch_loop(row.as_ptr(), core::ptr::null(), row.len(), zero) as usize;
        Some(Some((first, last)))
    }
}

// ---------------------------------------------------------------- lanes

/// The nibble-per-byte view of a byte mask: bit `4 i` of the result is
/// lane `i`'s high bit.
#[inline(always)]
unsafe fn nibbles(mask: uint8x16_t) -> u64 {
    vget_lane_u64::<0>(vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(
        mask,
    ))))
}

/// Bytes outside `lo..=hi`.
#[inline(always)]
unsafe fn outside(value: uint8x16_t, lo: uint8x16_t, hi: uint8x16_t) -> uint8x16_t {
    vorrq_u8(vcltq_u8(value, lo), vcgtq_u8(value, hi))
}

/// Which bytes end a run: outside the range, and (with a mark row `b`)
/// marked (`marked_pass` false) or unmarked (`marked_pass` true).
#[inline(always)]
unsafe fn fail_mask(
    a: *const u8,
    b: *const u8,
    i: usize,
    lo: uint8x16_t,
    hi: uint8x16_t,
    marked_pass: bool,
) -> uint8x16_t {
    let out = outside(vld1q_u8(a.add(i)), lo, hi);
    if b.is_null() {
        return out;
    }
    let marked = vmvnq_u8(vceqzq_u8(vld1q_u8(b.add(i))));
    if marked_pass {
        vbicq_u8(out, marked)
    } else {
        vorrq_u8(out, marked)
    }
}

#[inline(always)]
unsafe fn fail_scalar(
    a: *const u8,
    b: *const u8,
    i: usize,
    (lo, hi): Range,
    marked_pass: bool,
) -> bool {
    let out = !(lo..=hi).contains(&*a.add(i));
    if b.is_null() {
        return out;
    }
    let marked = *b.add(i) != 0;
    if marked_pass {
        out && !marked
    } else {
        out || marked
    }
}

/// The first index below `n` that ends a run, else `n`.
#[target_feature(enable = "neon")]
unsafe fn first_fail(
    a: *const u8,
    b: *const u8,
    n: usize,
    range: Range,
    marked_pass: bool,
) -> usize {
    let (lo, hi) = (vdupq_n_u8(range.0), vdupq_n_u8(range.1));
    let mut i = 0;
    while i + 16 <= n {
        let mask = nibbles(fail_mask(a, b, i, lo, hi, marked_pass));
        if mask != 0 {
            return i + mask.trailing_zeros() as usize / 4;
        }
        i += 16;
    }
    while i < n {
        if fail_scalar(a, b, i, range, marked_pass) {
            return i;
        }
        i += 1;
    }
    n
}

/// The last index below `n` that ends a run, else `-1`.
#[target_feature(enable = "neon")]
unsafe fn last_fail(
    a: *const u8,
    b: *const u8,
    n: usize,
    range: Range,
    marked_pass: bool,
) -> isize {
    let (lo, hi) = (vdupq_n_u8(range.0), vdupq_n_u8(range.1));
    let mut i = n;
    while i >= 16 {
        i -= 16;
        let mask = nibbles(fail_mask(a, b, i, lo, hi, marked_pass));
        if mask != 0 {
            return (i + 15 - mask.leading_zeros() as usize / 4) as isize;
        }
    }
    while i > 0 {
        i -= 1;
        if fail_scalar(a, b, i, range, marked_pass) {
            return i as isize;
        }
    }
    -1
}

unsafe fn first_mismatch_loop(a: *const u8, b: *const u8, n: usize, range: Range) -> usize {
    first_fail(a, b, n, range, false)
}

unsafe fn last_mismatch_loop(a: *const u8, b: *const u8, n: usize, range: Range) -> isize {
    last_fail(a, b, n, range, false)
}

unsafe fn first_fail_loop(
    a: *const u8,
    b: *const u8,
    n: usize,
    range: Range,
    marked_pass: bool,
) -> usize {
    first_fail(a, b, n, range, marked_pass)
}

unsafe fn last_fail_loop(
    a: *const u8,
    b: *const u8,
    n: usize,
    range: Range,
    marked_pass: bool,
) -> isize {
    last_fail(a, b, n, range, marked_pass)
}

#[inline(always)]
unsafe fn fill_loop(p: *mut u8, n: usize, value: u8) {
    core::ptr::write_bytes(p, value, n);
}

/// `dst[x] = 0` where `src[x] == 0`, else 255; returns the number of zeros.
#[target_feature(enable = "neon")]
unsafe fn binarize_loop(src: *const u8, dst: *mut u8, n: usize) -> usize {
    let mut zeros = 0usize;
    let mut i = 0;
    while i + 16 <= n {
        let zero = vceqzq_u8(vld1q_u8(src.add(i)));
        zeros += usize::from(vaddvq_u8(vshrq_n_u8::<7>(zero)));
        vst1q_u8(dst.add(i), vmvnq_u8(zero));
        i += 16;
    }
    while i < n {
        let is_zero = *src.add(i) == 0;
        zeros += usize::from(is_zero);
        *dst.add(i) = if is_zero { 0 } else { 255 };
        i += 1;
    }
    zeros
}

/// The in-register prefix minimum of `v` toward higher lanes: lane `i`
/// becomes the minimum over `k <= i` of `v[k] + i - k`, saturating. It does
/// not depend on the bytes before the register, so the scans below compute
/// it for the next register while the carry of this one is still on its way.
#[inline(always)]
unsafe fn block_forward(v: uint8x16_t) -> uint8x16_t {
    let inf = vdupq_n_u8(255);
    let v = vminq_u8(v, vqaddq_u8(vextq_u8::<15>(inf, v), vdupq_n_u8(1)));
    let v = vminq_u8(v, vqaddq_u8(vextq_u8::<14>(inf, v), vdupq_n_u8(2)));
    let v = vminq_u8(v, vqaddq_u8(vextq_u8::<12>(inf, v), vdupq_n_u8(4)));
    vminq_u8(v, vqaddq_u8(vextq_u8::<8>(inf, v), vdupq_n_u8(8)))
}

/// [`block_forward`] toward lower lanes.
#[inline(always)]
unsafe fn block_backward(v: uint8x16_t) -> uint8x16_t {
    let inf = vdupq_n_u8(255);
    let v = vminq_u8(v, vqaddq_u8(vextq_u8::<1>(v, inf), vdupq_n_u8(1)));
    let v = vminq_u8(v, vqaddq_u8(vextq_u8::<2>(v, inf), vdupq_n_u8(2)));
    let v = vminq_u8(v, vqaddq_u8(vextq_u8::<4>(v, inf), vdupq_n_u8(4)));
    vminq_u8(v, vqaddq_u8(vextq_u8::<8>(v, inf), vdupq_n_u8(8)))
}

/// `p[x] = min(p[x], p[x - 1] + 1)` from the left, `carry` before `p[0]`.
///
/// Two registers a step: both in-register scans first (independent of the
/// carry), then the carry, kept in a vector (`dup` from lane 15, no round
/// trip through a general register), applied to each in turn as `carry +
/// lane + 1`. The values are the one-register loop's. llvm-mca (2026-11-11,
/// cycles per 16 bytes, forward / backward) against the one-register loop
/// with its carry through a general register: Cortex-A55 45 / 44 -> 29 / 28,
/// A53 89 / 92 -> 53.5 / 55, A76 20.2 / 45.0 -> 9.1 / 9.1.
#[target_feature(enable = "neon")]
unsafe fn scan_forward_loop(p: *mut u8, n: usize, carry: u8) {
    const RAMP: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
    let ramp = vld1q_u8(RAMP.as_ptr());
    let mut carry = vdupq_n_u8(carry);
    let mut i = 0;
    while i + 32 <= n {
        let a = block_forward(vld1q_u8(p.add(i)));
        let b = block_forward(vld1q_u8(p.add(i + 16)));
        let a = vminq_u8(a, vqaddq_u8(carry, ramp));
        vst1q_u8(p.add(i), a);
        let b = vminq_u8(b, vqaddq_u8(vdupq_laneq_u8::<15>(a), ramp));
        vst1q_u8(p.add(i + 16), b);
        carry = vdupq_laneq_u8::<15>(b);
        i += 32;
    }
    if i + 16 <= n {
        let a = vminq_u8(block_forward(vld1q_u8(p.add(i))), vqaddq_u8(carry, ramp));
        vst1q_u8(p.add(i), a);
        carry = vdupq_laneq_u8::<15>(a);
        i += 16;
    }
    let mut carry = vgetq_lane_u8::<0>(carry);
    while i < n {
        carry = (*p.add(i)).min(carry.saturating_add(1));
        *p.add(i) = carry;
        i += 1;
    }
}

/// `p[x] = min(p[x], p[x + 1] + 1)` from the right, `carry` after the end;
/// two registers a step as [`scan_forward_loop`].
#[target_feature(enable = "neon")]
unsafe fn scan_backward_loop(p: *mut u8, n: usize, carry: u8) {
    const RAMP: [u8; 16] = [16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1];
    let ramp = vld1q_u8(RAMP.as_ptr());
    let mut carry = vdupq_n_u8(carry);
    let mut i = n;
    while i >= 32 {
        i -= 32;
        let b = block_backward(vld1q_u8(p.add(i + 16)));
        let a = block_backward(vld1q_u8(p.add(i)));
        let b = vminq_u8(b, vqaddq_u8(carry, ramp));
        vst1q_u8(p.add(i + 16), b);
        let a = vminq_u8(a, vqaddq_u8(vdupq_laneq_u8::<0>(b), ramp));
        vst1q_u8(p.add(i), a);
        carry = vdupq_laneq_u8::<0>(a);
    }
    if i >= 16 {
        i -= 16;
        let a = vminq_u8(block_backward(vld1q_u8(p.add(i))), vqaddq_u8(carry, ramp));
        vst1q_u8(p.add(i), a);
        carry = vdupq_laneq_u8::<0>(a);
    }
    let mut carry = vgetq_lane_u8::<0>(carry);
    while i > 0 {
        i -= 1;
        carry = (*p.add(i)).min(carry.saturating_add(1));
        *p.add(i) = carry;
    }
}

/// `row[x] = min(row[x], other[x] + 1)`, saturating.
#[target_feature(enable = "neon")]
unsafe fn min_increment_loop(row: *mut u8, other: *const u8, n: usize) {
    let one = vdupq_n_u8(1);
    let mut i = 0;
    while i + 16 <= n {
        let candidate = vqaddq_u8(vld1q_u8(other.add(i)), one);
        vst1q_u8(row.add(i), vminq_u8(vld1q_u8(row.add(i)), candidate));
        i += 16;
    }
    while i < n {
        *row.add(i) = (*row.add(i)).min((*other.add(i)).saturating_add(1));
        i += 1;
    }
}

/// `row[j] = min(row[j], min(other[j..j + 3]) + 1)`, saturating.
#[target_feature(enable = "neon")]
unsafe fn min_three_loop(row: *mut u8, other: *const u8, n: usize) {
    let one = vdupq_n_u8(1);
    let mut i = 0;
    while i + 16 <= n {
        let least = vminq_u8(
            vminq_u8(vld1q_u8(other.add(i)), vld1q_u8(other.add(i + 1))),
            vld1q_u8(other.add(i + 2)),
        );
        vst1q_u8(
            row.add(i),
            vminq_u8(vld1q_u8(row.add(i)), vqaddq_u8(least, one)),
        );
        i += 16;
    }
    while i < n {
        let least = (*other.add(i))
            .min(*other.add(i + 1))
            .min(*other.add(i + 2));
        *row.add(i) = (*row.add(i)).min(least.saturating_add(1));
        i += 1;
    }
}

/// `p[x] = min(p[x] * p[x], cap)`.
#[target_feature(enable = "neon")]
unsafe fn square_cap_loop(p: *mut u8, n: usize, cap: u8) {
    let limit = vdupq_n_u16(u16::from(cap));
    let mut i = 0;
    while i + 16 <= n {
        let v = vld1q_u8(p.add(i));
        let low = vminq_u16(vmull_u8(vget_low_u8(v), vget_low_u8(v)), limit);
        let high = vminq_u16(vmull_high_u8(v, v), limit);
        vst1q_u8(p.add(i), vcombine_u8(vmovn_u16(low), vmovn_u16(high)));
        i += 16;
    }
    while i < n {
        let d = u16::from(*p.add(i));
        *p.add(i) = d.saturating_mul(d).min(u16::from(cap)) as u8;
        i += 1;
    }
}

/// Sets the zero bytes to 255; returns how many there were.
#[target_feature(enable = "neon")]
unsafe fn mark_zeros_loop(p: *mut u8, n: usize) -> usize {
    let mut count = 0usize;
    let mut i = 0;
    while i + 16 <= n {
        let v = vld1q_u8(p.add(i));
        let zero = vceqzq_u8(v);
        count += usize::from(vaddvq_u8(vshrq_n_u8::<7>(zero)));
        vst1q_u8(p.add(i), vorrq_u8(v, zero));
        i += 16;
    }
    while i < n {
        if *p.add(i) == 0 {
            *p.add(i) = 255;
            count += 1;
        }
        i += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    /// The scalar references, copied from `filters::baseline` (whose
    /// functions take these kernels in a `neon` build).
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

    fn check_distance_rows() {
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
    fn neon_distance_rows_match_scalar() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.mask.distance_transform_l2",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.distance_transform_signed_l2_bias128",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.prepare_watershed",
                    daedalus_accel::Backend::Neon64,
                ),
            ],
            check_distance_rows,
        );
    }

    #[test]
    fn neon_distance_passes_match_scalar() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.mask.distance_transform",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.distance_transform_cityblock",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.distance_transform_chessboard",
                    daedalus_accel::Backend::Neon64,
                ),
            ],
            check_raster_passes,
        );
    }

    #[test]
    fn neon_flood_runs_match_scalar() {
        crate::accel::conform(
            "eidos.mask.clear_border",
            daedalus_accel::Backend::Neon64,
            check_runs,
        );
    }

    /// The seeded in-place flood's run growth and neighbour-run fill, against
    /// the `seeded_flood_fill_roi` / `enqueue_mask_neighbor_runs_in_place`
    /// byte loops.
    fn check_in_place_spans() {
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
    fn neon_flood_spans_match_scalar() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.mask.flood_fill_seeded",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.flood_fill_luma_tolerance",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.remove_small_holes",
                    daedalus_accel::Backend::Neon64,
                ),
            ],
            || {
                check_in_place_spans();
                check_luma_spans_and_extents();
            },
        );
    }
}
