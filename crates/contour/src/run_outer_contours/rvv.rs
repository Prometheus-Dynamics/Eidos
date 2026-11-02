#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The run quad tracer's lane work in RVV 1.0 (inline assembly in `.option
//! arch, +v`, the V bit read from `AT_HWCAP` by `eidos_frame::rvv`; without
//! V the scalar code runs). Written, untested on board.
//!
//! - Neighbour codes: after a paint, each pixel's 8-neighbour occupancy
//!   byte (bit `d` set when the neighbour in direction `d` is foreground)
//!   for the painted rows, from the foreground bit rows (`vlm.v` expands a
//!   row's bits to 0/1 bytes) and eight shifted byte loads, so a border
//!   step reads one byte instead of assembling its 3x3 window.
//!
//! The codes are integer and are the scalar window's neighbour bits, so the
//! walk takes the same steps. (A lane pass for the join's run overlaps was
//! measured and lost; see the RVV notes in TODO.md.)

use core::arch::asm;

pub(super) use eidos_frame::rvv::available;

/// One padded plane row expanded from its foreground bits (`bits`, `pitch`
/// bits) to 0/1 bytes in `out[1..=pitch]`; `out[0]` and `out[pitch + 1]`
/// stay 0.
///
/// # Safety
/// V is present; `bits` holds `pitch / 8` bytes, `out` `pitch + 2`;
/// `pitch` is a multiple of 64.
unsafe fn expand_row(bits: *const u8, pitch: usize, out: *mut u8) {
    asm!(
        ".option push",
        ".option arch, +v",
        "addi {o}, {o}, 1",
        "1:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vlm.v v0, ({b})",
        "vmv.v.i v8, 0",
        "vmerge.vim v8, v8, 1, v0",
        "vse8.v v8, ({o})",
        "srli {t}, {vl}, 3",
        "add {b}, {b}, {t}",
        "add {o}, {o}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 1b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) pitch => _,
        b = inout(reg) bits => _,
        o = inout(reg) out => _,
        out("v0") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _,
        out("v12") _, out("v13") _, out("v14") _, out("v15") _,
        options(nostack),
    );
}

/// The neighbour codes of plane rows `rows` (padded row indices, each with
/// a row above and below in the plane) into `codes` (one byte per plane
/// pixel, row pitch `pitch` pixels), from the foreground bytes `foreground`
/// (`pitch / 8` bytes a row). `bytes` is scratch.
pub(super) fn neighbour_codes(
    foreground: &[u8],
    pitch: usize,
    rows: core::ops::Range<usize>,
    codes: &mut [u8],
    bytes: &mut alloc::vec::Vec<u8>,
) {
    let row_bytes = pitch / 8;
    assert!(
        pitch.is_multiple_of(64) && rows.start >= 1,
        "padded plane rows"
    );
    assert!(
        (rows.end + 1) * row_bytes <= foreground.len(),
        "rows inside the plane"
    );
    assert!(rows.end * pitch <= codes.len(), "codes cover the rows");
    let line = pitch + 2;
    // Zeroed every call: the end bytes of each row must be 0.
    bytes.clear();
    bytes.resize(3 * line, 0);
    // SAFETY: V is present (checked by the caller); every row read lies in
    // `foreground` and every code written in `codes` (asserted); the three
    // byte rows are `line` long with a zero byte at each end, so the loads
    // at `x - 1` and `x + 1` stay inside them.
    unsafe {
        let base = bytes.as_mut_ptr();
        let slot = |r: usize| base.add((r % 3) * line);
        expand_row(
            foreground.as_ptr().add((rows.start - 1) * row_bytes),
            pitch,
            slot(rows.start - 1),
        );
        expand_row(
            foreground.as_ptr().add(rows.start * row_bytes),
            pitch,
            slot(rows.start),
        );
        for r in rows {
            expand_row(
                foreground.as_ptr().add((r + 1) * row_bytes),
                pitch,
                slot(r + 1),
            );
            row_codes(
                slot(r - 1),
                slot(r),
                slot(r + 1),
                pitch,
                codes.as_mut_ptr().add(r * pitch),
            );
        }
    }
}

/// One row's codes from its byte rows above, at and below (each with a
/// zero byte before pixel 0): bit 0 east, 1 south-east, 2 south, 3
/// south-west, 4 west, 5 north-west, 6 north, 7 north-east (the
/// `DIRECTIONS` order).
///
/// # Safety
/// V is present; the byte rows hold `pitch + 2` bytes, `out` `pitch`.
unsafe fn row_codes(
    above: *const u8,
    middle: *const u8,
    below: *const u8,
    pitch: usize,
    out: *mut u8,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "1:",
        "vsetvli {vl}, {n}, e8, m2, ta, ma",
        // east: middle x + 1 (byte index x + 2)
        "addi {t}, {m}, 2",
        "vle8.v v2, ({t})",
        // south-east
        "addi {t}, {b}, 2",
        "vle8.v v4, ({t})",
        "vsll.vi v4, v4, 1",
        "vor.vv v2, v2, v4",
        // south
        "addi {t}, {b}, 1",
        "vle8.v v4, ({t})",
        "vsll.vi v4, v4, 2",
        "vor.vv v2, v2, v4",
        // south-west
        "vle8.v v4, ({b})",
        "vsll.vi v4, v4, 3",
        "vor.vv v2, v2, v4",
        // west
        "vle8.v v4, ({m})",
        "vsll.vi v4, v4, 4",
        "vor.vv v2, v2, v4",
        // north-west
        "vle8.v v4, ({a})",
        "vsll.vi v4, v4, 5",
        "vor.vv v2, v2, v4",
        // north
        "addi {t}, {a}, 1",
        "vle8.v v4, ({t})",
        "vsll.vi v4, v4, 6",
        "vor.vv v2, v2, v4",
        // north-east
        "addi {t}, {a}, 2",
        "vle8.v v4, ({t})",
        "vsll.vi v4, v4, 7",
        "vor.vv v2, v2, v4",
        "vse8.v v2, ({o})",
        "add {a}, {a}, {vl}",
        "add {m}, {m}, {vl}",
        "add {b}, {b}, {vl}",
        "add {o}, {o}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 1b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) pitch => _,
        a = inout(reg) above => _,
        m = inout(reg) middle => _,
        b = inout(reg) below => _,
        o = inout(reg) out => _,
        out("v2") _, out("v3") _, out("v4") _, out("v5") _,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::super::{NEIGHBOUR_BITS, window_of_code};

    /// The code-indexed step table reads the scalar table at the window
    /// whose neighbour bits are the code, so the walk takes the same steps.
    #[test]
    fn code_windows_have_the_code_as_neighbour_bits() {
        for code in 0..=255u8 {
            assert_eq!(NEIGHBOUR_BITS[window_of_code(code)], code);
        }
    }
}
