#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! Hamming distances on 32-bit ARM NEON (inline assembly, `.fpu neon`;
//! NEON detected at run time by `eidos_frame::armv7`).
//!
//! Each row's 16-byte blocks of `query ^ row` are counted by `vcnt.8` and
//! accumulated pairwise into 16-bit lanes (`vpadal.u8`), then the lanes are
//! folded to one sum. Integer counts, so the distances are the scalar ones.
//! Written, untested on board.

use core::arch::asm;

use eidos_frame::armv7::available;

/// Hamming distances from `query` to every row of `train` into `out`;
/// returns the rows counted: all of them for an even word count (whole
/// 16-byte blocks), else 0, and 0 without NEON.
pub(crate) fn hamming_to_all(query: &[u64], train: &[u64], out: &mut [u32]) -> usize {
    let words = query.len();
    // A 16-bit lane gains at most 16 a block: 4095 blocks stay below 2^16.
    if words == 0
        || !words.is_multiple_of(2)
        || words / 2 > 4095
        || out.is_empty()
        || train.len() < out.len() * words
        || !available()
    {
        return 0;
    }
    // SAFETY: NEON is present; the query is `8 * words` bytes (a multiple of
    // 16), `train` holds `out.len()` rows of as many, and `out` one `u32` per
    // row.
    unsafe {
        hamming_rows(
            query.as_ptr().cast(),
            train.as_ptr().cast(),
            words * 8,
            out.as_mut_ptr(),
            out.len(),
        )
    };
    out.len()
}

/// The set bits of `query ^ row` over `n` bytes (a nonzero multiple of 16)
/// for `rows` consecutive rows of `train`, one `u32` each into `out`.
#[inline(never)]
unsafe fn hamming_rows(query: *const u8, train: *const u8, n: usize, out: *mut u32, rows: usize) {
    asm!(
        ".fpu neon",
        "2:",
        "mov {a}, {query}",
        "mov {left}, {n}",
        "vmov.i16 q8, #0",
        "1:",
        "vld1.8 {{d0, d1}}, [{a}]!",
        "vld1.8 {{d2, d3}}, [{b}]!",
        "veor q0, q0, q1",
        "vcnt.8 q0, q0",
        "vpadal.u8 q8, q0",
        "subs {left}, {left}, #16",
        "bne 1b",
        "vpaddl.u16 q8, q8",
        "vpaddl.u32 q8, q8",
        "vadd.i64 d16, d16, d17",
        "vmov.32 {t}, d16[0]",
        "str {t}, [{o}], #4",
        "subs {rows}, {rows}, #1",
        "bne 2b",
        query = in(reg) query,
        n = in(reg) n,
        a = out(reg) _,
        left = out(reg) _,
        t = out(reg) _,
        b = inout(reg) train => _,
        o = inout(reg) out => _,
        rows = inout(reg) rows => _,
        out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d16") _, out("d17") _,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::distance::hamming_scalar;
    use alloc::vec;
    use alloc::vec::Vec;

    fn words(n: usize, seed: u64) -> Vec<u64> {
        let mut s = seed;
        (0..n)
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                s
            })
            .collect()
    }

    /// The ARMv7 Hamming kernel against the scalar count, on every row count
    /// and descriptor size around the 16-byte blocks; odd word counts (and
    /// a core without NEON) count no row.
    #[test]
    fn armv7_hamming_matches_scalar() {
        crate::accel::conform(
            "eidos.features.match",
            daedalus_accel::Backend::Neon32,
            || {
                for &w in &[1usize, 2, 3, 4, 6, 8, 15, 16, 17, 32, 62, 64, 66, 130] {
                    for &rows in &[1usize, 3, 4, 5, 8, 9, 13, 31] {
                        let q = words(w, 11 + w as u64);
                        let mut t = words(w * rows, 77 + rows as u64);
                        // Identical and complementary rows hit the extremes.
                        t[..w].copy_from_slice(&q);
                        if rows > 1 {
                            for (d, s) in t[w..2 * w].iter_mut().zip(&q) {
                                *d = !*s;
                            }
                        }
                        let expect: Vec<u32> = (0..rows)
                            .map(|r| hamming_scalar(&q, &t[r * w..(r + 1) * w]))
                            .collect();
                        let mut out = vec![u32::MAX; rows];
                        let done = hamming_to_all(&q, &t, &mut out);
                        let counted = available() && w % 2 == 0;
                        assert_eq!(done, if counted { rows } else { 0 }, "w {w} rows {rows}");
                        assert_eq!(out[..done], expect[..done], "w {w} rows {rows}");
                    }
                }
            },
        );
    }
}
