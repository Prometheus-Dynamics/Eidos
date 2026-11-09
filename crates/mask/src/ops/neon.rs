#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! NEON kernels for the mask ops on AArch64 (opt-in `neon` feature). Written,
//! untested on board.
//!
//! `mask.reconstruct_morphology`: the binary reconstruction as a scanline
//! fill. The seeds are the runs of `marker & mask`; each run is grown to the
//! full unmarked `mask` run around it by 16-byte compares and marked with
//! one fill, and the rows above and below are searched for unmarked `mask`
//! runs touching it (4-connected: the run's columns; 8-connected: one more
//! on each side). The marked set is the set of `mask` pixels connected to a
//! seed, which is what the scalar breadth-first search marks, so the output
//! is the scalar output.

use alloc::vec::Vec;
use core::arch::aarch64::*;

/// The NEON form of `reconstruct_mask_rows`' propagation: `current` (zeroed,
/// `width * height`) gets 255 at every `mask` pixel connected to a pixel set
/// in both `marker` and `mask`. `stack` is the run stack (cleared, reused).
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
    if (0..height).any(|y| marker(y).is_none() || mask(y).is_none()) {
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
            // SAFETY: `x < width` and every row holds `width` bytes.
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
    // SAFETY: all spans lie in both rows.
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
                // SAFETY: `x < hi <= width`.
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

// ---------------------------------------------------------------- lanes

const LANE: usize = 16;

/// The nibble-per-byte view of a byte mask.
#[inline(always)]
unsafe fn nibbles(mask: uint8x16_t) -> u64 {
    vget_lane_u64::<0>(vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(
        mask,
    ))))
}

/// The first `i < n` with `a[i] != 0` and `b[i] != 0`; `n` if none.
unsafe fn first_seed_loop(a: *const u8, b: *const u8, n: usize) -> usize {
    first_loop::<0>(a, b, n)
}

/// The first `i < n` with `mask[i] != 0` and `marks[i] == 0`; `n` if none.
unsafe fn first_unmarked_set_loop(mask: *const u8, marks: *const u8, n: usize) -> usize {
    first_loop::<1>(mask, marks, n)
}

/// The first `i < n` with `mask[i] == 0` or `marks[i] != 0`; `n` if none.
unsafe fn first_unmarked_gap_loop(mask: *const u8, marks: *const u8, n: usize) -> usize {
    first_loop::<2>(mask, marks, n)
}

/// The first `i < n` with `a[i] == 0`; `n` if none.
unsafe fn first_unset_loop(a: *const u8, n: usize) -> usize {
    first_loop::<3>(a, a, n)
}

#[inline(always)]
fn hit<const MODE: u8>(a: u8, b: u8) -> bool {
    match MODE {
        0 => a != 0 && b != 0,
        1 => a != 0 && b == 0,
        2 => a == 0 || b != 0,
        _ => a == 0,
    }
}

/// The byte predicate as a lane mask (`MODE`: 0 `a && b`, 1 `a && !b`,
/// 2 `!a || b`, 3 `!a`).
#[inline(always)]
unsafe fn hit_lanes<const MODE: u8>(a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
    let (a_zero, b_zero) = (vceqzq_u8(a), vceqzq_u8(b));
    match MODE {
        0 => vmvnq_u8(vorrq_u8(a_zero, b_zero)),
        1 => vbicq_u8(b_zero, a_zero),
        2 => vornq_u8(a_zero, b_zero),
        _ => a_zero,
    }
}

#[target_feature(enable = "neon")]
unsafe fn first_loop<const MODE: u8>(a: *const u8, b: *const u8, n: usize) -> usize {
    let mut i = 0usize;
    while i + LANE <= n {
        let hits = nibbles(hit_lanes::<MODE>(vld1q_u8(a.add(i)), vld1q_u8(b.add(i))));
        if hits != 0 {
            return i + hits.trailing_zeros() as usize / 4;
        }
        i += LANE;
    }
    while i < n && !hit::<MODE>(*a.add(i), *b.add(i)) {
        i += 1;
    }
    i
}

/// The last `i < n` with `mask[i] == 0` or `marks[i] != 0`; -1 if none.
#[target_feature(enable = "neon")]
unsafe fn last_unmarked_gap_loop(mask: *const u8, marks: *const u8, n: usize) -> isize {
    let mut i = n;
    while i >= LANE {
        let at = i - LANE;
        let hits = nibbles(hit_lanes::<2>(
            vld1q_u8(mask.add(at)),
            vld1q_u8(marks.add(at)),
        ));
        if hits != 0 {
            return (at + (63 - hits.leading_zeros() as usize) / 4) as isize;
        }
        i = at;
    }
    while i > 0 {
        i -= 1;
        if hit::<2>(*mask.add(i), *marks.add(i)) {
            return i as isize;
        }
    }
    -1
}

/// `n` bytes of `value` at `p`.
unsafe fn fill_loop(p: *mut u8, n: usize, value: u8) {
    core::slice::from_raw_parts_mut(p, n).fill(value);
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
    fn neon_reconstruction_matches_scalar() {
        crate::accel::conform(
            "eidos.mask.reconstruct_morphology",
            daedalus_accel::Backend::Neon64,
            || {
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
                                .expect("neon");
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
