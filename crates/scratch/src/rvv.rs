//! RISC-V support for the bitset row scans: RVV 1.0 byte scans (inline
//! assembly in `.option arch, +v`) and Zbb word scans (`ctz` on 64-bit
//! words, compiled with `#[target_feature(enable = "zbb")]`). eidos-scratch
//! depends on no other Eidos crate, so this holds a small copy of
//! `eidos_frame::rvv`'s detection: the V bit of `AT_HWCAP` and the Zbb bit
//! of `riscv_hwprobe`, each read once and cached. Written, untested on
//! board.
//!
//! The scans return the scalar answers exactly: the first byte that is not
//! zero (or not full) is the first lane `vfirst.m` reports, or the lowest
//! set byte of the first non-zero word (`ctz / 8`, little-endian words).
#![allow(unsafe_code)]

use core::arch::asm;
use core::sync::atomic::{AtomicU8, Ordering};

#[allow(unused_imports)]
use crate::prelude::*;

/// Cached detection: bit 0 set once probed, bit 1 V, bit 2 Zbb.
static STATE: AtomicU8 = AtomicU8::new(0);
const PROBED: u8 = 1;
const HAS_V: u8 = 2;
const HAS_ZBB: u8 = 4;

#[inline]
fn state() -> u8 {
    let bits = STATE.load(Ordering::Relaxed);
    if bits & PROBED != 0 {
        return bits;
    }
    let bits = probe() | PROBED;
    STATE.store(bits, Ordering::Relaxed);
    bits
}

/// Whether the running core implements V.
#[inline]
pub(crate) fn available() -> bool {
    state() & HAS_V != 0
}

/// Whether the running core implements Zbb.
#[inline]
pub(crate) fn zbb() -> bool {
    state() & HAS_ZBB != 0
}

#[cfg(target_os = "linux")]
#[cold]
fn probe() -> u8 {
    const AT_HWCAP: core::ffi::c_ulong = 16;
    unsafe extern "C" {
        fn getauxval(kind: core::ffi::c_ulong) -> core::ffi::c_ulong;
    }
    // SAFETY: `getauxval` reads the process's auxiliary vector.
    let hwcap = unsafe { getauxval(AT_HWCAP) };
    let mut bits = 0;
    if hwcap & (1 << (b'V' - b'A')) != 0 {
        bits |= HAS_V;
    }
    // riscv_hwprobe(pairs, 1, 0, NULL, 0), key RISCV_HWPROBE_KEY_IMA_EXT_0
    // (4), Zbb bit 4.
    let mut pair: [u64; 2] = [4, 0];
    let ret: isize;
    // SAFETY: the syscall writes only the one key/value pair it is given.
    unsafe {
        asm!(
            "ecall",
            inlateout("a0") pair.as_mut_ptr() as isize => ret,
            in("a1") 1usize,
            in("a2") 0usize,
            in("a3") 0usize,
            in("a4") 0usize,
            in("a7") 258usize,
            options(nostack),
        );
    }
    if ret == 0 && pair[0] == 4 && pair[1] & (1 << 4) != 0 {
        bits |= HAS_ZBB;
    }
    bits
}

#[cfg(not(target_os = "linux"))]
fn probe() -> u8 {
    0
}

/// The scan forms, in the order the entries try them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scan {
    /// RVV byte lanes.
    Lanes,
    /// Zbb `ctz` over 64-bit words.
    Words,
}

/// The form the entries run: the lanes where the core has V, else the Zbb
/// words, else none (the scalar code runs). Measured under qemu (VLEN 128,
/// a row whose only set bit is in its last byte, per call): the lanes retire
/// 91, 91 and 100 instructions at widths 64, 320 and 1280, the Zbb words 151,
/// 259 and 664 (one `m8` strip covers 128 bytes).
#[inline]
fn pick() -> Option<Scan> {
    if available() {
        Some(Scan::Lanes)
    } else if zbb() {
        Some(Scan::Words)
    } else {
        None
    }
}

pub(crate) fn bitset_row_has_any_set(width: usize, row: &[u8]) -> Option<bool> {
    let scan = pick()?;
    Some(has_any_set(scan, width, row))
}

pub(crate) fn bitset_row_all_set(width: usize, row: &[u8]) -> Option<bool> {
    let scan = pick()?;
    Some(all_set(scan, width, row))
}

pub(crate) fn bitset_row_first_set(width: usize, row: &[u8]) -> Option<Option<usize>> {
    let scan = pick()?;
    Some(first_set(scan, width, row))
}

pub(crate) fn has_any_set(scan: Scan, width: usize, row: &[u8]) -> bool {
    if width == 0 {
        return false;
    }
    let byte_len = bitset_row_bytes(width).min(row.len());
    if byte_len == 0 {
        return false;
    }
    let full_bytes = width / 8;
    if first_byte(scan, &row[..full_bytes.min(byte_len)], false).is_some() {
        return true;
    }
    if width & 7 == 0 || full_bytes >= byte_len {
        return false;
    }
    (row[full_bytes] & bitset_tail_mask(width)) != 0
}

pub(crate) fn all_set(scan: Scan, width: usize, row: &[u8]) -> bool {
    if width == 0 {
        return false;
    }
    let byte_len = bitset_row_bytes(width).min(row.len());
    if byte_len == 0 {
        return false;
    }
    let full_bytes = width / 8;
    if first_byte(scan, &row[..full_bytes.min(byte_len)], true).is_some() {
        return false;
    }
    if width & 7 == 0 {
        return full_bytes <= byte_len;
    }
    full_bytes < byte_len && (row[full_bytes] & bitset_tail_mask(width)) == bitset_tail_mask(width)
}

pub(crate) fn first_set(scan: Scan, width: usize, row: &[u8]) -> Option<usize> {
    if width == 0 {
        return None;
    }
    let byte_len = bitset_row_bytes(width).min(row.len());
    if byte_len == 0 {
        return None;
    }
    let full_bytes = width / 8;
    if let Some(byte_index) = first_byte(scan, &row[..full_bytes.min(byte_len)], false) {
        return Some(byte_index * 8 + row[byte_index].trailing_zeros() as usize);
    }
    if width & 7 == 0 || full_bytes >= byte_len {
        return None;
    }
    let tail = row[full_bytes] & bitset_tail_mask(width);
    (tail != 0).then_some(full_bytes * 8 + tail.trailing_zeros() as usize)
}

/// The first byte of `values` that is not zero (`full`: not `0xff`).
fn first_byte(scan: Scan, values: &[u8], full: bool) -> Option<usize> {
    match scan {
        // SAFETY: the forms run only where `pick` found their extension.
        Scan::Lanes => unsafe { first_byte_lanes(values, full) },
        Scan::Words => unsafe { first_byte_words(values, full) },
    }
}

/// [`first_byte`] in RVV byte lanes.
///
/// # Safety
/// The core implements V.
unsafe fn first_byte_lanes(values: &[u8], full: bool) -> Option<usize> {
    let n = values.len();
    if n == 0 {
        return None;
    }
    // Bytes equal to `skip` are passed over.
    let skip = if full { 0xffusize } else { 0 };
    let found: isize;
    // SAFETY: V is present; each strip reads `vl <= rest` bytes of
    // `values`.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "mv {done}, zero",
            "1:",
            "vsetvli {vl}, {rest}, e8, m8, ta, ma",
            "vle8.v v8, ({p})",
            "vmsne.vx v0, v8, {skip}",
            "vfirst.m {at}, v0",
            "bgez {at}, 2f",
            "add {p}, {p}, {vl}",
            "add {done}, {done}, {vl}",
            "sub {rest}, {rest}, {vl}",
            "bnez {rest}, 1b",
            "li {done}, -1",
            "j 3f",
            "2:",
            "add {done}, {done}, {at}",
            "3:",
            ".option pop",
            vl = out(reg) _,
            at = out(reg) _,
            done = out(reg) found,
            rest = inout(reg) n => _,
            p = inout(reg) values.as_ptr() => _,
            skip = in(reg) skip,
            out("v0") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            options(nostack, readonly),
        );
    }
    usize::try_from(found).ok()
}

/// [`first_byte`] over 64-bit little-endian words with Zbb's `ctz`, then
/// the bytes past the last whole word.
///
/// # Safety
/// The core implements Zbb.
#[target_feature(enable = "zbb")]
unsafe fn first_byte_words(values: &[u8], full: bool) -> Option<usize> {
    let flip = if full { u64::MAX } else { 0 };
    let (words, tail) = values.as_chunks::<8>();
    for (index, word) in words.iter().enumerate() {
        let bits = u64::from_le_bytes(*word) ^ flip;
        if bits != 0 {
            return Some(index * 8 + (bits.trailing_zeros() / 8) as usize);
        }
    }
    let start = values.len() - tail.len();
    let flip = flip as u8;
    tail.iter()
        .position(|&byte| byte ^ flip != 0)
        .map(|offset| start + offset)
}

#[inline]
fn bitset_row_bytes(width: usize) -> usize {
    width.saturating_add(7) / 8
}

#[inline]
fn bitset_tail_mask(width: usize) -> u8 {
    let bits = width & 7;
    if bits == 0 {
        u8::MAX
    } else {
        (1u8 << bits) - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first_set_oracle(width: usize, row: &[u8]) -> Option<usize> {
        let byte_len = bitset_row_bytes(width).min(row.len());
        (0..width)
            .take_while(|bit| bit / 8 < byte_len)
            .find(|&bit| row[bit / 8] & (1 << (bit & 7)) != 0)
    }

    fn all_set_oracle(width: usize, row: &[u8]) -> bool {
        width > 0
            && (0..width).all(|bit| {
                let byte = bit / 8;
                byte < row.len() && row[byte] & (1 << (bit & 7)) != 0
            })
    }

    fn rows() -> Vec<(usize, Vec<u8>)> {
        let mut out = Vec::new();
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        for width in (0..300).chain([511, 512, 513, 1280, 4097]) {
            let bytes = bitset_row_bytes(width);
            for kind in 0..6 {
                // Empty, full, one bit at a random place, random, and the
                // same with a short row slice.
                let mut row = vec![if kind == 1 { 0xff } else { 0 }; bytes + (kind & 1)];
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                if kind == 2 && width > 0 {
                    let bit = seed as usize % width;
                    row[bit / 8] |= 1 << (bit & 7);
                }
                if kind == 3 && width > 0 {
                    let bit = seed as usize % width;
                    row.iter_mut().for_each(|b| *b = 0xff);
                    row[bit / 8] &= !(1 << (bit & 7));
                }
                if kind >= 4 {
                    for byte in row.iter_mut() {
                        seed ^= seed << 13;
                        seed ^= seed >> 7;
                        seed ^= seed << 17;
                        *byte = if seed.is_multiple_of(5) {
                            seed as u8
                        } else {
                            0
                        };
                    }
                }
                if kind == 5 && !row.is_empty() {
                    row.pop();
                }
                out.push((width, row));
            }
        }
        out
    }

    fn check(scan: Scan) {
        for (width, row) in rows() {
            assert_eq!(
                first_set(scan, width, &row),
                first_set_oracle(width, &row),
                "first {width}"
            );
            assert_eq!(
                has_any_set(scan, width, &row),
                first_set_oracle(width, &row).is_some(),
                "any {width}"
            );
            assert_eq!(
                all_set(scan, width, &row),
                all_set_oracle(width, &row),
                "all {width}"
            );
        }
    }

    #[test]
    fn rvv_row_scans_match_the_bit_oracle() {
        crate::accel::conform(
            "eidos.scratch.bitset_row_scan",
            daedalus_accel::Backend::Rvv,
            || {
                if available() {
                    check(Scan::Lanes);
                }
            },
        );
    }

    #[test]
    fn zbb_row_scans_match_the_bit_oracle() {
        let check_words = || {
            if zbb() {
                check(Scan::Words);
            }
        };
        if !zbb() || std::env::var_os("ACCEL_SCALAR_LANE").is_some() {
            return check_words();
        }
        let recorded = daedalus_accel::conform_with(
            daedalus_accel::Evidence::new(
                "eidos.scratch.bitset_row_scan",
                daedalus_accel::Backend::Rvv,
            )
            .variant("zbb")
            .extensions(&[daedalus_accel::Ext::Zbb]),
            || {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(check_words))
                    .map_err(|_| std::string::String::from("output differs from the oracle"))
            },
        );
        if !recorded {
            check_words();
        }
    }
}
