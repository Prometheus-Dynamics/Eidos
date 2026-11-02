#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! Descriptor distances in RVV 1.0 (inline assembly in `.option arch, +v`,
//! the V bit read from `AT_HWCAP` by `eidos_frame::rvv`).
//!
//! Hamming: the C908 has no vector popcount (no Zvbb), so each byte of
//! `query ^ row` is counted through a 16-entry nibble table (`vrgather`),
//! and a widening sum reduces the row's bytes. Integer counts, so the
//! distances are the scalar ones; nothing depends on VLEN beyond
//! `VLEN >= 128` (the table's 16 lanes). L2 stays on the portable kernel.

use core::arch::asm;

use eidos_frame::rvv::available;

/// The set bits of each nibble value.
static NIBBLE_BITS: [u8; 16] = [0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4];

/// Hamming distances from `query` to every row of `train` into `out`;
/// returns the rows counted (0 without V).
pub(crate) fn hamming_to_all(query: &[u64], train: &[u64], out: &mut [u32]) -> usize {
    let words = query.len();
    if words == 0 || out.is_empty() || !available() || train.len() < out.len() * words {
        return 0;
    }
    // SAFETY: V is present; the query is `8 words` bytes, `train` holds
    // `out.len()` rows of as many, and `out` one `u32` per row.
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

/// The set bits of `query ^ row` over `n` bytes for `rows` consecutive
/// rows of `train`, one `u32` each into `out`.
#[inline(never)]
unsafe fn hamming_rows(query: *const u8, train: *const u8, n: usize, out: *mut u32, rows: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        // The nibble table in v8 (16 lanes of e8 fit at VLEN 128 and m1).
        "vsetivli zero, 16, e8, m1, ta, ma",
        "vle8.v v8, ({lut})",
        // A zero e16 seed for the widening sums.
        "vsetivli zero, 1, e16, m1, ta, ma",
        "vmv.s.x v11, zero",
        "2:",
        "mv {a}, {query}",
        "mv {left}, {n}",
        "li {acc}, 0",
        "1:",
        "vsetvli {vl}, {left}, e8, m1, ta, ma",
        "vle8.v v1, ({a})",
        "vle8.v v2, ({b})",
        "vxor.vv v1, v1, v2",
        "vand.vi v2, v1, 15",
        "vsrl.vi v1, v1, 4",
        "vrgather.vv v3, v8, v2",
        "vrgather.vv v4, v8, v1",
        "vadd.vv v3, v3, v4",
        // Bytes of at most 8 summed into an e16 lane (at most VLEN of them).
        "vwredsumu.vs v10, v3, v11",
        "vsetivli zero, 1, e16, m1, ta, ma",
        "vmv.x.s {t}, v10",
        // The sum is below 2^15: no sign to strip.
        "add {acc}, {acc}, {t}",
        "add {a}, {a}, {vl}",
        "add {b}, {b}, {vl}",
        "sub {left}, {left}, {vl}",
        "bnez {left}, 1b",
        "sw {acc}, 0({o})",
        "addi {o}, {o}, 4",
        "addi {rows}, {rows}, -1",
        "bnez {rows}, 2b",
        ".option pop",
        lut = in(reg) NIBBLE_BITS.as_ptr(),
        query = in(reg) query,
        n = in(reg) n,
        vl = out(reg) _,
        left = out(reg) _,
        a = out(reg) _,
        b = inout(reg) train => _,
        o = inout(reg) out => _,
        rows = inout(reg) rows => _,
        t = out(reg) _,
        acc = out(reg) _,
        out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v8") _,
        out("v10") _, out("v11") _,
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

    /// The RVV Hamming kernel against the scalar count, on every row count
    /// and on descriptors around every strip length (with V; without it the
    /// kernel counts no row).
    #[test]
    fn rvv_hamming_matches_scalar() {
        crate::accel::conform("eidos.features.match", daedalus_accel::Backend::Rvv, || {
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
                    assert_eq!(done, if available() { rows } else { 0 });
                    assert_eq!(out[..done], expect[..done], "w {w} rows {rows}");
                }
            }
        });
    }
}
