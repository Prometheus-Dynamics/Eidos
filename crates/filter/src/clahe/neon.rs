#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The CLAHE tile mapping on AArch64 (opt-in `neon` feature): each tile row
//! looked up in its equalization table by `tbl` over four registers (the
//! 64-bin table directly by the pixel shifted right by 2; the 256-entry
//! table as four 64-byte windows, each `tbx` only touching the lanes its
//! rebased index keeps in range). The histograms and the clip-limit tables
//! stay scalar. A table lookup is exact. Written, untested on board.

use core::arch::aarch64::*;

/// NEON is baseline on AArch64.
#[inline(always)]
pub(super) fn available() -> bool {
    true
}

/// `row[x] = table[row[x] >> shift]` (`shift` 0 with a 256-entry table, 2
/// with a 64-entry one).
pub(super) fn map_row(row: &mut [u8], table: &[u8], shift: u8) -> bool {
    assert!(table.len() << shift >= 256, "the table covers every byte");
    // SAFETY: NEON is baseline on AArch64; the assert sizes the windows read.
    unsafe {
        if shift == 2 {
            map_64(row, table);
        } else {
            map_256(row, table);
        }
    }
    true
}

#[target_feature(enable = "neon")]
unsafe fn map_64(row: &mut [u8], table: &[u8]) {
    let t = vld1q_u8_x4(table.as_ptr());
    let p = row.as_mut_ptr();
    let n = row.len();
    let mut i = 0usize;
    while i + 16 <= n {
        vst1q_u8(p.add(i), vqtbl4q_u8(t, vshrq_n_u8::<2>(vld1q_u8(p.add(i)))));
        i += 16;
    }
    if i + 8 <= n {
        vst1_u8(p.add(i), vqtbl4_u8(t, vshr_n_u8::<2>(vld1_u8(p.add(i)))));
        i += 8;
    }
    for value in &mut row[i..] {
        *value = table[usize::from(*value >> 2)];
    }
}

#[target_feature(enable = "neon")]
unsafe fn map_256(row: &mut [u8], table: &[u8]) {
    let t0 = vld1q_u8_x4(table.as_ptr());
    let t1 = vld1q_u8_x4(table.as_ptr().add(64));
    let t2 = vld1q_u8_x4(table.as_ptr().add(128));
    let t3 = vld1q_u8_x4(table.as_ptr().add(192));
    let step = vdupq_n_u8(64);
    let step8 = vdup_n_u8(64);
    let p = row.as_mut_ptr();
    let n = row.len();
    let mut i = 0usize;
    while i + 16 <= n {
        let mut index = vld1q_u8(p.add(i));
        let mut out = vqtbl4q_u8(t0, index);
        index = vsubq_u8(index, step);
        out = vqtbx4q_u8(out, t1, index);
        index = vsubq_u8(index, step);
        out = vqtbx4q_u8(out, t2, index);
        index = vsubq_u8(index, step);
        out = vqtbx4q_u8(out, t3, index);
        vst1q_u8(p.add(i), out);
        i += 16;
    }
    if i + 8 <= n {
        let mut index = vld1_u8(p.add(i));
        let mut out = vqtbl4_u8(t0, index);
        index = vsub_u8(index, step8);
        out = vqtbx4_u8(out, t1, index);
        index = vsub_u8(index, step8);
        out = vqtbx4_u8(out, t2, index);
        index = vsub_u8(index, step8);
        out = vqtbx4_u8(out, t3, index);
        vst1_u8(p.add(i), out);
        i += 8;
    }
    for value in &mut row[i..] {
        *value = table[usize::from(*value)];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    #[test]
    fn neon_tile_rows_match_scalar() {
        crate::accel::conform_all(
            &[
                ("eidos.filter.clahe", daedalus_accel::Backend::Neon64),
                ("eidos.filter.clahe_64bin", daedalus_accel::Backend::Neon64),
            ],
            || {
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
