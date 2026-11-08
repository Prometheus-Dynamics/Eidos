#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The CLAHE tile mapping on riscv64: each tile row looked up in its
//! equalization table by an RVV byte gather (`vluxei8` with the pixel, or
//! the pixel shifted right by 2 for the 64-bin tables, as the offset), in
//! `.option arch, +v` (opt-in `rvv` feature, the V bit read from `AT_HWCAP`
//! by `eidos_frame::rvv`). The histograms and the clip-limit tables stay
//! scalar. A table lookup is exact. Written, untested on board.

use core::arch::asm;

/// `row[x] = table[row[x] >> shift]` (`shift` 0 with a 256-entry table, 2
/// with a 64-entry one); `false` without V.
pub(super) fn map_row(row: &mut [u8], table: &[u8], shift: u8) -> bool {
    if !eidos_frame::rvv::available() {
        return false;
    }
    assert!(table.len() << shift >= 256, "the table covers every byte");
    if !row.is_empty() {
        // SAFETY: V is present; every offset `byte >> shift` is inside `table`.
        unsafe {
            map_loop(
                row.as_mut_ptr(),
                row.len(),
                table.as_ptr(),
                usize::from(shift),
            )
        };
    }
    true
}

#[inline(never)]
unsafe fn map_loop(p: *mut u8, n: usize, table: *const u8, shift: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vle8.v v8, ({p})",
        "vsrl.vx v8, v8, {shift}",
        "vluxei8.v v16, ({table}), v8",
        "vse8.v v16, ({p})",
        "add {p}, {p}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        n = inout(reg) n => _,
        p = inout(reg) p => _,
        table = in(reg) table,
        shift = in(reg) shift,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    /// The lane says whether V is present (`RVV_EXPECT_V`).
    #[test]
    fn lane_v_state_is_the_expected_one() {
        let Ok(expect) = std::env::var("RVV_EXPECT_V") else {
            return;
        };
        assert_eq!(eidos_frame::rvv::available(), expect == "1");
    }

    #[test]
    fn rvv_tile_rows_match_scalar() {
        crate::accel::conform_all(
            &[
                ("eidos.filter.clahe", daedalus_accel::Backend::Rvv),
                ("eidos.filter.clahe_64bin", daedalus_accel::Backend::Rvv),
            ],
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                let table: Vec<u8> = (0..256u32).map(|i| (i * 167 + 13) as u8).collect();
                for n in (0..=70).chain([127, 128, 129, 255, 256, 257, 513, 1283]) {
                    let row: Vec<u8> = (0..n).map(|i| (i * 31 + i / 7) as u8).collect();
                    for shift in [0u8, 2] {
                        let want: Vec<u8> =
                            row.iter().map(|&v| table[(v >> shift) as usize]).collect();
                        let mut got = row.clone();
                        let table = &table[..256 >> shift];
                        assert!(map_row(&mut got, table, shift));
                        assert_eq!(got, want, "n {n} shift {shift}");
                    }
                }
            },
        );
    }
}
