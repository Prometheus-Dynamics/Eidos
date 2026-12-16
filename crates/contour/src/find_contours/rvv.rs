#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! RVV 1.0 kernels for the boundary tracers on riscv64 (opt-in `rvv`
//! feature, inline assembly in `.option arch, +v`, the V bit read from
//! `AT_HWCAP` by `eidos_frame::rvv`). Written, untested on board.
//!
//! The tracers walk one border pixel at a time (a serial chain); what runs
//! as vector lanes is the raster work around them: the Suzuki-Abe label
//! rows (`mask != 0` as 0/1 with the row's count), the run scans that find
//! border starts (the next zero / nonzero byte by `vfirst.m`, and the
//! foreground run walk that also reports the last label above 1, `lnbd`, as
//! a masked index maximum), and the run scans of the run linker and the
//! component tracers. Byte compares only, so every result is the scalar one.

use core::arch::asm;
use eidos_frame::rvv::available;

/// Strips of the `lnbd` walk: indices stay below 256 at SEW 8.
const STRIP: usize = 128;

/// The first `i` in `x..end` with `row[i] != 0` (`end` if none); `None`
/// without V.
#[inline]
pub(crate) fn skip_zero(row: &[u8], x: usize, end: usize) -> Option<usize> {
    scan(row, x, end, false)
}

/// The first `i` in `x..end` with `row[i] == 0` (`end` if none); `None`
/// without V.
#[inline]
pub(crate) fn skip_nonzero(row: &[u8], x: usize, end: usize) -> Option<usize> {
    scan(row, x, end, true)
}

fn scan(row: &[u8], x: usize, end: usize, zero: bool) -> Option<usize> {
    if !available() {
        return None;
    }
    let end = end.min(row.len());
    if x >= end {
        return Some(x);
    }
    // SAFETY: V is present; `x..end` lies inside `row`.
    Some(x + unsafe { first_loop(row.as_ptr().add(x), end - x, zero) })
}

/// `dst[x] = u8::from(src[x] != 0)` over `width`; returns the count of
/// ones. `None` without V.
pub(crate) fn labels_from_mask(src: &[u8], dst: &mut [u8], width: usize) -> Option<usize> {
    if !available() {
        return None;
    }
    let (src, dst) = (&src[..width], &mut dst[..width]);
    if width == 0 {
        return Some(0);
    }
    // SAFETY: V is present; both rows hold `width` bytes.
    Some(unsafe { labels_loop(src.as_ptr(), dst.as_mut_ptr(), width) })
}

/// The Suzuki-Abe foreground walk (`advance_suzuki_foreground_u8_row`):
/// the first `i` in `x..end` whose low seven bits are zero (`end` if none),
/// with `lnbd` set to the last low value above 1 before it. `None` without V.
pub(crate) fn advance_suzuki(row: &[u8], x: usize, end: usize, lnbd: &mut i32) -> Option<usize> {
    if !available() {
        return None;
    }
    let end = end.min(row.len());
    let mut x = x;
    while x < end {
        let n = (end - x).min(STRIP);
        // SAFETY: V is present; `x..x + n` lies inside `row`.
        let (stop, last) = unsafe { suzuki_strip(row.as_ptr().add(x), n) };
        if last >= 0 {
            *lnbd = i32::from(row[x + last as usize] & 0x7f);
        }
        if stop < n {
            return Some(x + stop);
        }
        x += n;
    }
    Some(x)
}

/// The first index of `p[..n]` that is zero (`zero`) or nonzero; `n` if none.
#[inline(never)]
unsafe fn first_loop(p: *const u8, n: usize, zero: bool) -> usize {
    let done: usize;
    asm!(
        ".option push",
        ".option arch, +v",
        "mv {done}, zero",
        "1:",
        "vsetvli {vl}, {rest}, e8, m8, ta, ma",
        "vle8.v v8, ({p})",
        "vmsne.vi v0, v8, 0",
        "beqz {zero}, 2f",
        "vmnot.m v0, v0",
        "2:",
        "vfirst.m {at}, v0",
        "bgez {at}, 3f",
        "add {p}, {p}, {vl}",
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
        p = inout(reg) p => _,
        zero = in(reg) usize::from(zero),
        options(nostack),
    );
    done
}

#[inline(never)]
unsafe fn labels_loop(src: *const u8, dst: *mut u8, n: usize) -> usize {
    let count: usize;
    asm!(
        ".option push",
        ".option arch, +v",
        "mv {c}, zero",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vle8.v v8, ({src})",
        "vmsne.vi v0, v8, 0",
        "vcpop.m {t}, v0",
        "add {c}, {c}, {t}",
        "vmv.v.i v16, 0",
        "vmerge.vim v16, v16, 1, v0",
        "vse8.v v16, ({dst})",
        "add {src}, {src}, {vl}",
        "add {dst}, {dst}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        c = out(reg) count,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        options(nostack),
    );
    count
}

/// One strip of `n <= STRIP` bytes: the first index whose low seven bits are
/// zero (`n` if none) and the last index before it whose low value is above
/// 1 (-1 if none).
#[inline(never)]
unsafe fn suzuki_strip(p: *const u8, n: usize) -> (usize, isize) {
    let stop: usize;
    let last: isize;
    asm!(
        ".option push",
        ".option arch, +v",
        "mv {s}, zero",
        "li {l}, -1",
        "1:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "add {t}, {p}, {s}",
        "vle8.v v8, ({t})",
        "vand.vx v8, v8, {low}",
        "vmseq.vi v0, v8, 0",
        "vfirst.m {at}, v0",
        "mv {lim}, {vl}",
        "bltz {at}, 2f",
        "mv {lim}, {at}",
        "2:",
        "vid.v v16",
        "vmsltu.vx v1, v16, {lim}",
        "vmsgtu.vi v2, v8, 1",
        "vmand.mm v0, v1, v2",
        "vcpop.m {t}, v0",
        "beqz {t}, 3f",
        "vmv.s.x v24, zero",
        "vredmaxu.vs v24, v16, v24, v0.t",
        "vmv.x.s {t}, v24",
        "andi {t}, {t}, 255",
        "add {l}, {s}, {t}",
        "3:",
        "add {s}, {s}, {lim}",
        "bgez {at}, 4f",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 1b",
        "4:",
        ".option pop",
        vl = out(reg) _,
        at = out(reg) _,
        lim = out(reg) _,
        t = out(reg) _,
        s = out(reg) stop,
        l = out(reg) last,
        n = inout(reg) n => _,
        p = in(reg) p,
        low = in(reg) 0x7fusize,
        options(nostack),
    );
    (stop, last)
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

    /// The lane says whether V is present (`RVV_EXPECT_V`).
    #[test]
    fn lane_v_state_is_the_expected_one() {
        let Ok(expect) = std::env::var("RVV_EXPECT_V") else {
            return;
        };
        assert_eq!(available(), expect == "1");
    }

    fn check() {
        if !available() {
            return;
        }
        for width in widths() {
            for density in [0u64, 2, 8, 14, 16] {
                let row = bytes(width as u64 * 41 + density, width, density, false);
                let mut labels = std::vec![7u8; width];
                let count = labels_from_mask(&row, &mut labels, width).expect("V");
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
                    let got_stop = advance_suzuki(&suzuki, x, end, &mut got_lnbd).expect("V");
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
    fn rvv_tracer_row_scans_match_scalar() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.contour.suzuki_abe_external_border_following",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.contour.suzuki_abe_ccomp_border_following",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.contour.suzuki_abe_ccomp_border_following_release_scratch",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.contour.link_runs_external_boundaries",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.contour.link_runs_ccomp_boundaries",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.contour.connected_component_boundaries",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.contour.connected_component_external_boundaries",
                    daedalus_accel::Backend::Rvv,
                ),
            ],
            check,
        );
    }
}
