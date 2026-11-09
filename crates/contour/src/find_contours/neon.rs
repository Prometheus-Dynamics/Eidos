#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! NEON kernels for the boundary tracers on AArch64 (opt-in `neon` feature).
//! Written, untested on board.
//!
//! The tracers walk one border pixel at a time (a serial chain); what runs
//! as vector lanes is the raster work around them: the Suzuki-Abe label
//! rows (`mask != 0` as 0/1 with the row's count), the run scans that find
//! border starts (the next zero / nonzero byte, and the foreground run walk
//! that also reports the last label above 1, `lnbd`), and the run scans of
//! the run linker and the component tracers. Byte compares only, so every
//! result is the scalar one.

use core::arch::aarch64::*;

const LANE: usize = 16;

/// The first `i` in `x..end` with `row[i] != 0` (`end` if none).
#[inline]
pub(crate) fn skip_zero(row: &[u8], x: usize, end: usize) -> Option<usize> {
    Some(scan(row, x, end, false))
}

/// The first `i` in `x..end` with `row[i] == 0` (`end` if none).
#[inline]
pub(crate) fn skip_nonzero(row: &[u8], x: usize, end: usize) -> Option<usize> {
    Some(scan(row, x, end, true))
}

fn scan(row: &[u8], x: usize, end: usize, zero: bool) -> usize {
    let end = end.min(row.len());
    if x >= end {
        return x;
    }
    // SAFETY: NEON is baseline on AArch64; `x..end` lies inside `row`.
    x + unsafe { first_loop(row.as_ptr().add(x), end - x, zero) }
}

/// `dst[x] = u8::from(src[x] != 0)` over `width`; returns the count of ones.
pub(crate) fn labels_from_mask(src: &[u8], dst: &mut [u8], width: usize) -> Option<usize> {
    let (src, dst) = (&src[..width], &mut dst[..width]);
    // SAFETY: NEON is baseline on AArch64; both rows hold `width` bytes.
    Some(unsafe { labels_loop(src.as_ptr(), dst.as_mut_ptr(), width) })
}

/// The Suzuki-Abe foreground walk (`advance_suzuki_foreground_u8_row`):
/// the first `i` in `x..end` whose low seven bits are zero (`end` if none),
/// with `lnbd` set to the last low value above 1 before it.
pub(crate) fn advance_suzuki(row: &[u8], x: usize, end: usize, lnbd: &mut i32) -> Option<usize> {
    let end = end.min(row.len());
    // SAFETY: NEON is baseline on AArch64; the walk stays inside `x..end`.
    Some(unsafe { suzuki_loop(row, x, end, lnbd) })
}

/// The nibble-per-byte view of a byte mask.
#[inline(always)]
unsafe fn nibbles(mask: uint8x16_t) -> u64 {
    vget_lane_u64::<0>(vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(
        mask,
    ))))
}

/// The first index of `p[..n]` that is zero (`zero`) or nonzero; `n` if none.
#[target_feature(enable = "neon")]
unsafe fn first_loop(p: *const u8, n: usize, zero: bool) -> usize {
    let mut i = 0usize;
    while i + LANE <= n {
        let zeros = nibbles(vceqzq_u8(vld1q_u8(p.add(i))));
        let hits = if zero { zeros } else { !zeros };
        if hits != 0 {
            return i + hits.trailing_zeros() as usize / 4;
        }
        i += LANE;
    }
    while i < n && (*p.add(i) == 0) != zero {
        i += 1;
    }
    i
}

#[target_feature(enable = "neon")]
unsafe fn labels_loop(src: *const u8, dst: *mut u8, n: usize) -> usize {
    let one = vdupq_n_u8(1);
    let mut count = 0usize;
    let mut i = 0usize;
    while i + LANE <= n {
        let labels = vminq_u8(vld1q_u8(src.add(i)), one);
        vst1q_u8(dst.add(i), labels);
        count += usize::from(vaddvq_u8(labels));
        i += LANE;
    }
    while i < n {
        let label = u8::from(*src.add(i) != 0);
        *dst.add(i) = label;
        count += usize::from(label);
        i += 1;
    }
    count
}

#[target_feature(enable = "neon")]
unsafe fn suzuki_loop(row: &[u8], mut x: usize, end: usize, lnbd: &mut i32) -> usize {
    let low_bits = vdupq_n_u8(0x7f);
    let one = vdupq_n_u8(1);
    while x + LANE <= end {
        let low = vandq_u8(vld1q_u8(row.as_ptr().add(x)), low_bits);
        let zeros = nibbles(vceqzq_u8(low));
        // Label lanes before the stop: every lane when no zero is in it.
        let before = if zeros == 0 {
            u64::MAX
        } else {
            (1u64 << zeros.trailing_zeros()) - 1
        };
        let above = nibbles(vcgtq_u8(low, one)) & before;
        if above != 0 {
            let last = (63 - above.leading_zeros() as usize) / 4;
            *lnbd = i32::from(row[x + last] & 0x7f);
        }
        if zeros != 0 {
            return x + zeros.trailing_zeros() as usize / 4;
        }
        x += LANE;
    }
    while x < end {
        let value = row[x] & 0x7f;
        if value == 0 {
            return x;
        }
        if value > 1 {
            *lnbd = i32::from(value);
        }
        x += 1;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    fn bytes(seed: u64, n: usize, density: u64, labels: bool) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                if state % 16 >= density {
                    // A zero, or with labels a right-flagged zero low value.
                    if labels && state.is_multiple_of(7) {
                        0x80
                    } else {
                        0
                    }
                } else if labels {
                    if state.is_multiple_of(5) {
                        (state >> 8) as u8
                    } else {
                        1
                    }
                } else {
                    state as u8 | 1
                }
            })
            .collect()
    }

    fn widths() -> impl Iterator<Item = usize> {
        (0..=70).chain([95, 127, 128, 129, 255, 256, 257, 511, 513, 1283])
    }

    fn check() {
        for width in widths() {
            for density in [0u64, 2, 8, 14, 16] {
                let row = bytes(width as u64 * 41 + density, width, density, false);
                let mut labels = std::vec![7u8; width];
                let count = labels_from_mask(&row, &mut labels, width).expect("neon");
                let want: Vec<u8> = row.iter().map(|&v| u8::from(v != 0)).collect();
                assert_eq!(
                    (count, &labels),
                    (want.iter().filter(|&&v| v == 1).count(), &want)
                );
                let suzuki = bytes(width as u64 * 3 + density, width, density, true);
                for x in 0..=width {
                    let end = width - (width - x) / 3;
                    let mut want_zero = x;
                    while want_zero < end && row[want_zero] == 0 {
                        want_zero += 1;
                    }
                    let mut want_one = x;
                    while want_one < end && row[want_one] != 0 {
                        want_one += 1;
                    }
                    assert_eq!(
                        skip_zero(&row, x, end),
                        Some(want_zero.max(x)),
                        "zero w {width} x {x}"
                    );
                    assert_eq!(
                        skip_nonzero(&row, x, end),
                        Some(want_one.max(x)),
                        "one w {width} x {x}"
                    );
                    let (mut want_lnbd, mut got_lnbd) = (-5i32, -5i32);
                    let mut want_stop = x;
                    while want_stop < end {
                        let value = suzuki[want_stop] & 0x7f;
                        if value == 0 {
                            break;
                        }
                        if value > 1 {
                            want_lnbd = i32::from(value);
                        }
                        want_stop += 1;
                    }
                    let got_stop = advance_suzuki(&suzuki, x, end, &mut got_lnbd).expect("neon");
                    assert_eq!(
                        (got_stop.max(x), got_lnbd),
                        (want_stop.max(x), want_lnbd),
                        "suzuki w {width} x {x}"
                    );
                }
            }
        }
    }

    #[test]
    fn neon_tracer_row_scans_match_scalar() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.contour.suzuki_abe_external_border_following",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.contour.suzuki_abe_ccomp_border_following",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.contour.suzuki_abe_ccomp_border_following_release_scratch",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.contour.link_runs_external_boundaries",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.contour.link_runs_ccomp_boundaries",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.contour.connected_component_boundaries",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.contour.connected_component_external_boundaries",
                    daedalus_accel::Backend::Neon64,
                ),
            ],
            check,
        );
    }
}
